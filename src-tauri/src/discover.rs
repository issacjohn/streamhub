//! Unified discovery powered by TMDB.
//!
//! We fetch each built-in service's TMDB provider id for the chosen region, then
//! ask TMDB for popular movies and TV available with that provider. Only
//! metadata and artwork URLs are stored; playback always happens on the
//! provider's own site.

use crate::services::{self, BUILTINS};
use crate::{cache_dir, net};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DiscoverItem {
    pub id: String,
    pub tmdb_id: i64,
    pub media_type: String,
    pub title: String,
    pub overview: String,
    pub poster_url: String,
    pub backdrop_url: String,
    pub year: String,
    pub rating: f64,
    pub popularity: f64,
    pub provider_service: String,
    pub provider_name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DiscoverRow {
    pub service_id: String,
    pub service_name: String,
    pub tmdb_provider_id: i64,
    pub tmdb_provider_name: String,
    pub items: Vec<DiscoverItem>,
}

/// Bump when the shape or selection of cached rows changes, so older cached
/// feeds are refetched instead of shown.
pub const FEED_VERSION: u32 = 2;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DiscoverFeed {
    #[serde(default)]
    pub version: u32,
    pub fetched_at: u64,
    pub region: String,
    pub rows: Vec<DiscoverRow>,
}

fn tmdb_get(api_key: &str, path_and_query: &str, timeout_secs: u64) -> Result<Value, String> {
    let key = api_key.trim();
    let (url, headers): (String, Vec<(String, String)>) = if key.starts_with("eyJ") {
        (
            format!("https://api.themoviedb.org/3{path_and_query}"),
            vec![
                ("Authorization".to_string(), format!("Bearer {key}")),
                ("Accept".to_string(), "application/json".to_string()),
            ],
        )
    } else {
        let sep = if path_and_query.contains('?') { '&' } else { '?' };
        (
            format!(
                "https://api.themoviedb.org/3{path_and_query}{sep}api_key={}",
                services::encode_component(key)
            ),
            vec![("Accept".to_string(), "application/json".to_string())],
        )
    };
    let header_refs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let bytes = net::get(&url, &header_refs, timeout_secs)?;
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|e| format!("TMDB returned an unexpected response: {e}"))?;
    if let Some(message) = value.get("status_message").and_then(|v| v.as_str()) {
        return Err(message.to_string());
    }
    Ok(value)
}

fn discover_list(
    api_key: &str,
    region: &str,
    provider_id: i64,
    media_type: &str,
    service_id: &str,
    provider_name: &str,
) -> Result<Vec<DiscoverItem>, String> {
    let min_votes = if media_type == "movie" { 40 } else { 25 };
    let path = format!(
        "/discover/{media_type}?with_watch_providers={provider_id}&watch_region={region}\
         &sort_by=popularity.desc&vote_count.gte={min_votes}&vote_average.gte=6.0\
         &include_adult=false&include_video=false&language=en-US&page=1"
    );
    let value = tmdb_get(api_key, &path, 30)?;
    let mut items = Vec::new();
    if let Some(results) = value.get("results").and_then(|v| v.as_array()) {
        for entry in results {
            let Some(tmdb_id) = entry.get("id").and_then(|v| v.as_i64()) else {
                continue;
            };
            let title = if media_type == "movie" {
                entry.get("title").and_then(|v| v.as_str())
            } else {
                entry.get("name").and_then(|v| v.as_str())
            };
            let Some(title) = title.filter(|t| !t.trim().is_empty()) else {
                continue;
            };
            let Some(poster) = entry.get("poster_path").and_then(|v| v.as_str()) else {
                continue;
            };
            let backdrop = entry
                .get("backdrop_path")
                .and_then(|v| v.as_str())
                .unwrap_or(poster);
            let date = if media_type == "movie" {
                entry.get("release_date").and_then(|v| v.as_str()).unwrap_or("")
            } else {
                entry.get("first_air_date").and_then(|v| v.as_str()).unwrap_or("")
            };
            let year = if date.len() >= 4 { date[..4].to_string() } else { String::new() };
            let rating = entry.get("vote_average").and_then(|v| v.as_f64()).unwrap_or(0.0);
            items.push(DiscoverItem {
                id: format!("{media_type}-{tmdb_id}"),
                tmdb_id,
                media_type: media_type.to_string(),
                title: title.trim().to_string(),
                overview: entry
                    .get("overview")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string(),
                poster_url: format!("https://image.tmdb.org/t/p/w500{poster}"),
                backdrop_url: format!("https://image.tmdb.org/t/p/w780{backdrop}"),
                year,
                rating: (rating * 10.0).round() / 10.0,
                popularity: entry.get("popularity").and_then(|v| v.as_f64()).unwrap_or(0.0),
                provider_service: service_id.to_string(),
                provider_name: provider_name.to_string(),
            });
        }
    }
    Ok(items)
}

/// Keep a full pool of movies *and* TV for each service, then interleave them
/// by popularity so the All view is mixed and the Movies / TV filters each
/// still have a full row (instead of a popularity-sorted TV-heavy top 16).
fn interleave_items(mut movies: Vec<DiscoverItem>, mut shows: Vec<DiscoverItem>, limit_each: usize) -> Vec<DiscoverItem> {
    let by_pop = |a: &DiscoverItem, b: &DiscoverItem| {
        b.popularity
            .partial_cmp(&a.popularity)
            .unwrap_or(std::cmp::Ordering::Equal)
    };
    movies.sort_by(by_pop);
    shows.sort_by(by_pop);
    movies.truncate(limit_each);
    shows.truncate(limit_each);
    let mut out = Vec::with_capacity(movies.len() + shows.len());
    let mut movies = movies.into_iter();
    let mut shows = shows.into_iter();
    loop {
        let m = movies.next();
        let s = shows.next();
        if let Some(item) = m.clone() {
            out.push(item);
        }
        if let Some(item) = s.clone() {
            out.push(item);
        }
        if m.is_none() && s.is_none() {
            break;
        }
    }
    out
}

fn fetch_row(
    api_key: &str,
    region: &str,
    service_id: &str,
    provider_id: i64,
    provider_name: &str,
) -> Result<DiscoverRow, String> {
    let movie = discover_list(api_key, region, provider_id, "movie", service_id, provider_name);
    let tv = discover_list(api_key, region, provider_id, "tv", service_id, provider_name);
    let mut movies: Vec<DiscoverItem> = Vec::new();
    let mut shows: Vec<DiscoverItem> = Vec::new();
    let mut first_error: Option<String> = None;
    match movie {
        Ok(list) => movies = list,
        Err(e) => first_error = Some(e),
    }
    match tv {
        Ok(list) => shows = list,
        Err(e) => {
            if first_error.is_none() {
                first_error = Some(e);
            }
        }
    }
    if movies.is_empty() && shows.is_empty() {
        if let Some(e) = first_error {
            return Err(e);
        }
    }
    let items = interleave_items(movies, shows, 20);
    Ok(DiscoverRow {
        service_id: service_id.to_string(),
        service_name: services::find_builtin(service_id)
            .map(|b| b.name.to_string())
            .unwrap_or_else(|| service_id.to_string()),
        tmdb_provider_id: provider_id,
        tmdb_provider_name: provider_name.to_string(),
        items,
    })
}

/// Fetch one row of popular movies + TV per signed-in built-in service.
pub fn fetch(api_key: &str, region: &str, allowed: &[String]) -> Result<Vec<DiscoverRow>, String> {
    if allowed.is_empty() {
        return Err("Connect a service first — once you're signed in it appears here with recommendations.".to_string());
    }
    let region = region.trim().to_uppercase();
    let providers_value = tmdb_get(
        api_key,
        &format!(
            "/watch/providers/movie?watch_region={}&language=en-US",
            services::encode_component(&region)
        ),
        25,
    )?;
    let mut providers: Vec<(i64, String)> = Vec::new();
    if let Some(results) = providers_value.get("results").and_then(|v| v.as_array()) {
        for entry in results {
            if let (Some(id), Some(name)) = (
                entry.get("provider_id").and_then(|v| v.as_i64()),
                entry.get("provider_name").and_then(|v| v.as_str()),
            ) {
                providers.push((id, name.to_string()));
            }
        }
    }
    if providers.is_empty() {
        return Err(format!("TMDB returned no streaming providers for {region}."));
    }

    let mut matches: Vec<(String, i64, String)> = Vec::new();
    for builtin in BUILTINS {
        if !allowed.iter().any(|id| id == builtin.id) {
            continue;
        }
        if let Some((provider_id, provider_name)) = services::match_provider(builtin.id, &providers) {
            matches.push((builtin.id.to_string(), provider_id, provider_name));
        }
    }
    if matches.is_empty() {
        return Err(format!(
            "None of your connected services are listed on TMDB for {region}. Try another region or connect more services."
        ));
    }

    let mut handles = Vec::new();
    for (service_id, provider_id, provider_name) in matches {
        let key = api_key.trim().to_string();
        let region = region.clone();
        handles.push(std::thread::spawn(move || {
            fetch_row(&key, &region, &service_id, provider_id, &provider_name)
        }));
    }

    let mut rows: Vec<DiscoverRow> = Vec::new();
    let mut first_error: Option<String> = None;
    for handle in handles {
        match handle.join() {
            Ok(Ok(row)) => {
                if !row.items.is_empty() {
                    rows.push(row);
                }
            }
            Ok(Err(e)) => {
                if first_error.is_none() {
                    first_error = Some(e);
                }
            }
            Err(_) => {}
        }
    }
    if rows.is_empty() {
        if let Some(e) = first_error {
            return Err(e);
        }
        return Err("No recommendations came back for this region yet.".to_string());
    }
    rows.sort_by_key(|row| services::index_of(&row.service_id));
    Ok(rows)
}

fn allowed_signature(allowed: &[String]) -> String {
    let mut ids: Vec<&str> = allowed.iter().map(String::as_str).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for id in ids {
        for byte in id.bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

pub fn cache_path(region: &str, allowed: &[String]) -> PathBuf {
    cache_dir().join(format!(
        "discover_{}_{}.json",
        region.to_lowercase(),
        allowed_signature(allowed)
    ))
}

pub fn load_cache(region: &str, allowed: &[String]) -> Option<DiscoverFeed> {
    let bytes = std::fs::read(cache_path(region, allowed)).ok()?;
    let feed: DiscoverFeed = serde_json::from_slice(&bytes).ok()?;
    if feed.version == FEED_VERSION && feed.region.eq_ignore_ascii_case(region) {
        Some(feed)
    } else {
        None
    }
}

pub fn save_cache(feed: &DiscoverFeed, allowed: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(cache_dir()).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(feed).map_err(|e| e.to_string())?;
    std::fs::write(cache_path(&feed.region, allowed), bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: i64, media_type: &str, popularity: f64) -> DiscoverItem {
        DiscoverItem {
            id: format!("{media_type}-{id}"),
            tmdb_id: id,
            media_type: media_type.to_string(),
            title: format!("Title {id}"),
            overview: String::new(),
            poster_url: String::new(),
            backdrop_url: String::new(),
            year: "2026".to_string(),
            rating: 7.5,
            popularity,
            provider_service: "netflix".to_string(),
            provider_name: "Netflix".to_string(),
        }
    }

    #[test]
    fn rows_keep_full_movie_and_tv_pools() {
        let movies: Vec<DiscoverItem> = (0..25).map(|i| item(i, "movie", 100.0 - i as f64)).collect();
        let shows: Vec<DiscoverItem> = (0..25).map(|i| item(100 + i, "tv", 200.0 - i as f64)).collect();
        let out = interleave_items(movies, shows, 20);
        assert_eq!(out.len(), 40);
        assert_eq!(out.iter().filter(|i| i.media_type == "movie").count(), 20);
        assert_eq!(out.iter().filter(|i| i.media_type == "tv").count(), 20);
        // Interleaved: best movie, best show, second best movie, second best show...
        assert_eq!(out[0].media_type, "movie");
        assert_eq!(out[0].tmdb_id, 0);
        assert_eq!(out[1].media_type, "tv");
        assert_eq!(out[1].tmdb_id, 100);
        assert_eq!(out[2].tmdb_id, 1);
        assert_eq!(out[3].tmdb_id, 101);
    }

    #[test]
    fn rows_handle_one_sided_or_small_pools() {
        let movies: Vec<DiscoverItem> = (0..3).map(|i| item(i, "movie", i as f64)).collect();
        let out = interleave_items(movies, Vec::new(), 20);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].tmdb_id, 2, "sorted by popularity, descending");
        let out = interleave_items(vec![item(1, "movie", 1.0)], vec![item(2, "tv", 1.0), item(3, "tv", 2.0)], 20);
        assert_eq!(out.iter().map(|i| i.tmdb_id).collect::<Vec<_>>(), vec![1, 3, 2]);
    }

    #[test]
    fn old_cache_feeds_are_ignored() {
        let old = r#"{"fetched_at":1,"region":"IN","rows":[]}"#;
        let parsed: DiscoverFeed = serde_json::from_str(old).unwrap();
        assert_eq!(parsed.version, 0);
        assert_ne!(parsed.version, FEED_VERSION);
    }
}

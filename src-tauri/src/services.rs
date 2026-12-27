//! Built-in streaming services and their public web entry points.
//!
//! StreamHub only navigates to each provider's own website. No stream URLs,
//! tokens, DRM keys, or account data live here.

pub struct Builtin {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    /// Public on-site search URL template, where the provider supports one.
    /// `{q}` is replaced with the URL-encoded query.
    pub search: Option<&'static str>,
    /// Lower-case names used to match TMDB / JustWatch provider listings.
    pub tmdb_names: &'static [&'static str],
}

pub const BUILTINS: &[Builtin] = &[
    Builtin {
        id: "netflix",
        name: "Netflix",
        url: "https://www.netflix.com/browse",
        search: Some("https://www.netflix.com/search?q={q}"),
        tmdb_names: &["netflix", "netflix basic with ads", "netflix standard with ads"],
    },
    Builtin {
        id: "prime-video",
        name: "Prime Video",
        url: "https://www.primevideo.com/",
        search: Some("https://www.primevideo.com/search?phrase={q}"),
        tmdb_names: &[
            "amazon prime video",
            "prime video",
            "amazon prime video with ads",
            "amazon prime video free with ads",
        ],
    },
    Builtin {
        id: "disney-plus",
        name: "Disney+",
        url: "https://www.disneyplus.com/",
        search: Some("https://www.disneyplus.com/search?q={q}"),
        tmdb_names: &["disney plus", "disney+"],
    },
    Builtin {
        id: "hbo-max",
        name: "HBO Max",
        url: "https://play.hbomax.com/",
        search: None,
        tmdb_names: &["hbo max", "max", "hbo max amazon channel"],
    },
    Builtin {
        id: "apple-tv-plus",
        name: "Apple TV+",
        url: "https://tv.apple.com/",
        search: Some("https://tv.apple.com/search?term={q}"),
        tmdb_names: &["apple tv plus", "apple tv+", "apple tv", "apple tv amazon channel"],
    },
    Builtin {
        id: "jiohotstar",
        name: "JioHotstar",
        url: "https://www.jiohotstar.com/",
        search: None,
        tmdb_names: &["jiohotstar", "jio hotstar", "disney+ hotstar", "hotstar"],
    },
    Builtin {
        id: "youtube",
        name: "YouTube",
        url: "https://www.youtube.com/",
        search: Some("https://www.youtube.com/results?search_query={q}"),
        tmdb_names: &["youtube", "youtube premium", "youtube with ads"],
    },
    Builtin {
        id: "hulu",
        name: "Hulu",
        url: "https://www.hulu.com/",
        search: Some("https://www.hulu.com/search?q={q}"),
        tmdb_names: &["hulu"],
    },
    Builtin {
        id: "crunchyroll",
        name: "Crunchyroll",
        url: "https://www.crunchyroll.com/",
        search: Some("https://www.crunchyroll.com/search?q={q}"),
        tmdb_names: &["crunchyroll"],
    },
    Builtin {
        id: "paramount-plus",
        name: "Paramount+",
        url: "https://www.paramountplus.com/",
        search: None,
        tmdb_names: &["paramount plus", "paramount+"],
    },
    Builtin {
        id: "peacock",
        name: "Peacock",
        url: "https://www.peacocktv.com/",
        search: None,
        tmdb_names: &["peacock", "peacock premium", "peacock premium plus"],
    },
];

pub fn find_builtin(id: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.id == id)
}

pub fn index_of(id: &str) -> usize {
    BUILTINS.iter().position(|b| b.id == id).unwrap_or(usize::MAX)
}

/// Percent-encode a query-string value (RFC 3986 unreserved characters kept).
pub fn encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

/// Build a public on-site search URL for a built-in service.
pub fn search_url(service_id: &str, query: &str) -> Option<String> {
    let b = find_builtin(service_id)?;
    let template = b.search?;
    Some(template.replace("{q}", &encode_component(query)))
}

/// Find the best matching TMDB provider id for a built-in service.
pub fn match_provider(service_id: &str, providers: &[(i64, String)]) -> Option<(i64, String)> {
    let b = find_builtin(service_id)?;
    let mut best: Option<(usize, i64, String)> = None;
    for (_priority, (pid, name)) in providers.iter().enumerate() {
        let lower = name.trim().to_lowercase();
        let exact = b.tmdb_names.iter().position(|n| *n == lower);
        let contains = b
            .tmdb_names
            .iter()
            .position(|n| lower.contains(*n) || n.contains(&lower.as_str()));
        let score = match (exact, contains) {
            (Some(i), _) => Some(i),
            (None, Some(i)) => Some(100 + i),
            _ => None,
        };
        if let Some(score) = score {
            let replace = match &best {
                None => true,
                Some((best_score, _, _)) => score < *best_score,
            };
            if replace {
                best = Some((score, *pid, name.clone()));
            }
        }
    }
    best.map(|(_, pid, name)| (pid, name))
}

//! Best-effort login detection for the embedded player.
//!
//! We never read passwords or page contents. We only look at:
//! - whether the current URL is a login/auth route, and
//! - the *names* of cookies present in that service's own WebView2 profile.
//!
//! Strong, service-specific auth cookies mark a service as connected on their
//! own. For services whose session cookie name is generic (`session`, etc.),
//! we additionally require that the player has visited a login route and has
//! since navigated away from it, which avoids false positives on the public
//! homepage. The player bar also offers an "I'm signed in" confirmation for
//! unusual sign-in flows (popups, QR codes, modal logins).

pub fn looks_like_login_url(url: Option<&str>) -> bool {
    let Some(url) = url else { return false };
    let lower = url.to_ascii_lowercase();
    let after = lower.splitn(2, "://").nth(1).unwrap_or(&lower);
    let mut parts = after.splitn(2, '/');
    let host = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    let path = format!("/{}", rest.split(['?', '#']).next().unwrap_or(""));

    if host.starts_with("auth.")
        || host.starts_with("login.")
        || host.starts_with("signin.")
        || host.starts_with("accounts.")
    {
        return true;
    }
    const MARKERS: &[&str] = &[
        "/login",
        "/loginhelp",
        "/signin",
        "/sign-in",
        "/auth",
        "/identity",
        "/oauth",
        "/account/login",
        "/accounts/login",
        "/session/new",
        "/users/sign_in",
        "/verification",
        "/verify",
        "/otp",
        "/mfa",
        "/challenge",
        "/two-step",
        "/2sv",
        // Amazon / Prime Video sign-in and verification paths
        "/ap/signin",
        "/ap/register",
        "/ap/mfa",
        "/ap/cvf",
        "/ap/challenge",
        "/gp/sign-in",
    ];
    MARKERS.iter().any(|marker| {
        path == *marker
            || path.starts_with(&format!("{marker}/"))
            || path.contains(&format!("{marker}?"))
            || path.contains(&format!("{marker}/"))
    })
}

fn has_any(names_lower: &[String], wanted: &[&str]) -> bool {
    wanted.iter().any(|w| names_lower.iter().any(|n| n == w))
}

/// Amazon signs in with region-specific token cookies: `at-main`,
/// `at-main-av`, `at-acbin`, `sess-at-main-av`, `sess-at-acbin`, etc.
fn prime_auth_cookie(names_lower: &[String]) -> bool {
    names_lower
        .iter()
        .any(|n| n.starts_with("at-") || n.starts_with("sess-at-"))
}

/// Cookies that only appear after a successful sign-in for that service.
pub fn strong_auth_cookie(service_id: &str, names_lower: &[String]) -> bool {
    match service_id {
        "netflix" => has_any(names_lower, &["netflixid", "securenetflixid"]),
        "prime-video" => prime_auth_cookie(names_lower),
        "apple-tv-plus" => has_any(names_lower, &["myacinfo", "dsid"]),
        "jiohotstar" => has_any(names_lower, &["userup", "sessionuserup"]),
        "youtube" => has_any(names_lower, &["sapisid", "__secure-3papisid", "login_info"]),
        "crunchyroll" => has_any(names_lower, &["etp_rt"]),
        _ => false,
    }
}

/// Session-style cookies that indicate a signed-in session once the player has
/// been through a login route and left it.
pub fn session_cookie_present(service_id: &str, names_lower: &[String]) -> bool {
    match service_id {
        "disney-plus" => has_any(
            names_lower,
            &["dssession", "dssessionthru", "refresh_token", "access_token", "session"],
        ),
        "hbo-max" => has_any(names_lower, &["session", "sat", "refresh_token", "access_token"]),
        "jiohotstar" => has_any(
            names_lower,
            &[
                "userup",
                "sessionuserup",
                "userpid",
                "session",
                "sessionid",
                "refresh_token",
                "access_token",
                "jwt",
            ],
        ),
        "hulu" => has_any(names_lower, &["session", "hulu_session", "refresh_token", "access_token"]),
        "paramount-plus" => has_any(
            names_lower,
            &["session", "sessionid", "pp_session", "refresh_token", "access_token"],
        ),
        "peacock" => has_any(names_lower, &["session", "peacock_session", "refresh_token", "access_token"]),
        "netflix" => has_any(names_lower, &["netflixid", "securenetflixid"]),
        "prime-video" => prime_auth_cookie(names_lower),
        "apple-tv-plus" => has_any(names_lower, &["myacinfo", "dsid"]),
        "youtube" => has_any(names_lower, &["sapisid", "__secure-3papisid", "login_info"]),
        "crunchyroll" => has_any(names_lower, &["etp_rt", "session_id"]),
        // Custom services: generic auth-like cookie names, still gated on
        // having visited and left a login route.
        _ => names_lower.iter().any(|name| {
            ["auth", "token", "session", "sess", "jwt", "userid", "user_id", "sid"]
                .iter()
                .any(|key| name.contains(key))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn login_routes_are_detected() {
        assert!(looks_like_login_url(Some("https://www.netflix.com/login")));
        assert!(looks_like_login_url(Some("https://www.netflix.com/loginhelp")));
        assert!(looks_like_login_url(Some("https://www.disneyplus.com/identity/login")));
        assert!(looks_like_login_url(Some("https://auth.hbomax.com/auth/login")));
        assert!(looks_like_login_url(Some("https://www.netflix.com/verify?code=1")));
        assert!(!looks_like_login_url(Some("https://www.netflix.com/browse")));
        assert!(!looks_like_login_url(Some("https://play.hbomax.com/")));
    }

    #[test]
    fn strong_cookies_detect_sign_in() {
        assert!(strong_auth_cookie("netflix", &names(&["netflixid", "session"])));
        assert!(strong_auth_cookie("prime-video", &names(&["at-main"])));
        assert!(strong_auth_cookie("prime-video", &names(&["at-main-av", "av-profile"])));
        assert!(strong_auth_cookie("prime-video", &names(&["sess-at-acbin"])));
        assert!(!strong_auth_cookie("prime-video", &names(&["session-id", "x-acbin"])));
        assert!(strong_auth_cookie("jiohotstar", &names(&["userup", "userpid"])));
        assert!(strong_auth_cookie("jiohotstar", &names(&["sessionuserup"])));
        assert!(strong_auth_cookie("apple-tv-plus", &names(&["dsid"])));
        assert!(!strong_auth_cookie("apple-tv-plus", &names(&["itspod", "media-user-token"])));
        assert!(strong_auth_cookie("youtube", &names(&["sapisid"])));
    }

    #[test]
    fn session_cookies_for_generic_services() {
        assert!(session_cookie_present("hbo-max", &names(&["session"])));
        assert!(!session_cookie_present("hbo-max", &names(&["session-id"])));
        assert!(session_cookie_present("my-custom", &names(&["auth_token"])));
    }
}

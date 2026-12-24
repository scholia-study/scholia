//! The page a visitor was after when login or registration interrupted them,
//! carried as a `redirect` query parameter until they can be sent back to it.

use oauth2::url::form_urlencoded;

const MAX_RETURN_PATH: usize = 1024;

/// Accepts only a path on the frontend. `//host` and backslashes are refused
/// because browsers can read them as another origin.
pub fn parse_return_path(value: String) -> Option<String> {
    let is_site_path = value.len() <= MAX_RETURN_PATH
        && value.starts_with('/')
        && !value.starts_with("//")
        && !value.contains(|c: char| c == '\\' || c.is_control());
    is_site_path.then_some(value)
}

/// `base` with one query parameter, plus `redirect` when there is a page to
/// return to.
pub fn url_with_return_path(
    base: &str,
    (key, value): (&str, &str),
    return_path: Option<&str>,
) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    query.append_pair(key, value);
    if let Some(path) = return_path {
        query.append_pair("redirect", path);
    }
    format!("{base}?{}", query.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_path_must_stay_on_the_site() {
        let path = "/user/collegia/join/abc?x=1";
        assert_eq!(parse_return_path(path.into()).as_deref(), Some(path));

        let too_long = format!("/{}", "a".repeat(MAX_RETURN_PATH));
        for rejected in [
            "",
            "user/collegia",
            "https://evil.com",
            "@evil.com",
            ".evil.com",
            "//evil.com",
            "/\\evil.com",
            "/\t/evil.com",
            &too_long,
        ] {
            assert_eq!(parse_return_path(rejected.into()), None, "{rejected:?}");
        }
    }

    #[test]
    fn return_path_is_encoded_into_the_url() {
        let error = ("error", "oauth_cancelled");
        assert_eq!(
            url_with_return_path("https://x.org/login", error, Some("/a?b=c&d\"")),
            "https://x.org/login?error=oauth_cancelled&redirect=%2Fa%3Fb%3Dc%26d%22"
        );
        assert_eq!(
            url_with_return_path("https://x.org/login", error, None),
            "https://x.org/login?error=oauth_cancelled"
        );
    }
}

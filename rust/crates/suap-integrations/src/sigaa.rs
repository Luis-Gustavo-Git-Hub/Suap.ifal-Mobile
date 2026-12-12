//! URL and service boundaries for the official IFAL SIGAA portal.
//!
//! SIGAA has an independent login and cookie session from SUAP. Platform
//! transports must apply this origin check to the initial request and every
//! redirect, and must never forward cookies from another service.

pub const SIGAA_ORIGIN: &str = "https://sigaa.ifal.edu.br";
pub const SIGAA_LOGIN_URL: &str = "https://sigaa.ifal.edu.br/sigaa/verTelaLogin.do";

/// Returns true only for HTTPS URLs on the official SIGAA host.
///
/// This parser intentionally accepts only the canonical hostname and its
/// default TLS port. User info, escaped authorities, control characters and
/// backslashes are rejected before the URL reaches a platform transport.
pub fn is_official_sigaa_url(url: &str) -> bool {
    if url
        .bytes()
        .any(|byte| byte.is_ascii_control() || byte == b'\\')
    {
        return false;
    }

    let Some(authority_and_path) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = authority_and_path
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let path_and_query = &authority_and_path[authority.len()..];
    let path = path_and_query.split(['?', '#']).next().unwrap_or_default();

    (authority.eq_ignore_ascii_case("sigaa.ifal.edu.br")
        || authority.eq_ignore_ascii_case("sigaa.ifal.edu.br:443"))
        && (path.is_empty() || safe_absolute_path(path))
}

/// Builds a URL for an absolute path on the official SIGAA host.
///
/// Callers pass a portal path such as `/sigaa/portais/discente/discente.jsf`;
/// authority-relative paths, traversal segments and URL delimiters are not
/// accepted. Query parameters should be encoded by the request builder.
pub fn official_sigaa_url(path: &str) -> Option<String> {
    if !safe_absolute_path(path) || path.bytes().any(|byte| matches!(byte, b'?' | b'#')) {
        return None;
    }

    Some(format!("{SIGAA_ORIGIN}{path}"))
}

fn safe_absolute_path(path: &str) -> bool {
    if !path.starts_with('/')
        || path.starts_with("//")
        || path
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b'\\')
    {
        return false;
    }

    let Some(decoded) = percent_decode(path) else {
        return false;
    };
    let Ok(decoded) = std::str::from_utf8(&decoded) else {
        return false;
    };
    !decoded.starts_with("//")
        && !decoded
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b'\\')
        && !decoded
            .split('/')
            .any(|segment| segment == "." || segment == "..")
}

fn percent_decode(value: &str) -> Option<Vec<u8>> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'%' {
            decoded.push(bytes[index]);
            index += 1;
            continue;
        }

        let high = *bytes.get(index + 1)?;
        let low = *bytes.get(index + 2)?;
        decoded.push((hex_value(high)? << 4) | hex_value(low)?);
        index += 3;
    }
    Some(decoded)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_https_on_the_exact_sigaa_origin() {
        assert!(is_official_sigaa_url(SIGAA_LOGIN_URL));
        assert!(is_official_sigaa_url("https://SIGAA.IFAL.EDU.BR/sigaa/"));
        assert!(is_official_sigaa_url("https://sigaa.ifal.edu.br:443/"));

        for url in [
            "http://sigaa.ifal.edu.br/sigaa/",
            "https://sigaa.ifal.edu.br.evil.example/",
            "https://sigaa.ifal.edu.br@evil.example/",
            "https://evil.example/sigaa.ifal.edu.br/",
            "https://sigaa.ifal.edu.br:444/",
            "https://sigaa.ifal.edu.br\\@evil.example/",
            "https://sigaa.ifal.edu.br/%0d%0aHost:evil.example",
            "https://sigaa.ifal.edu.br\n.evil.example/",
        ] {
            assert!(!is_official_sigaa_url(url), "unexpectedly allowed {url:?}");
        }
    }

    #[test]
    fn builds_only_safe_absolute_paths_on_sigaa() {
        assert_eq!(
            official_sigaa_url("/sigaa/portais/discente/discente.jsf"),
            Some(format!(
                "{SIGAA_ORIGIN}/sigaa/portais/discente/discente.jsf"
            )),
        );

        for path in [
            "",
            "sigaa/",
            "//evil.example/path",
            "/sigaa/../accounts/login",
            "/sigaa/%2e%2e/accounts/login",
            "/sigaa/\r\nHost:evil.example",
            "/sigaa/path?next=https://evil.example/",
            "/sigaa/path#fragment",
            "/sigaa\\@evil.example/path",
        ] {
            assert_eq!(
                official_sigaa_url(path),
                None,
                "unexpectedly accepted {path:?}"
            );
        }
    }
}

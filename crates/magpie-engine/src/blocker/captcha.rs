const WEB_SCHEMES: [&str; 2] = ["http://", "https://"];

const CAPTCHA_DOMAINS: [&str; 15] = [
    "recaptcha.net",
    "hcaptcha.com",
    "challenges.cloudflare.com",
    "arkoselabs.com",
    "funcaptcha.com",
    "friendlycaptcha.com",
    "friendlycaptcha.eu",
    "frcapi.com",
    "geetest.com",
    "datadome.co",
    "captcha-delivery.com",
    "awswaf.com",
    "mtcaptcha.com",
    "keycaptcha.com",
    "capy.me",
];

const SCOPED_PATHS: [(&str, &str); 4] = [
    ("google.com", "/recaptcha/"),
    ("gstatic.com", "/recaptcha/"),
    ("cdn.jsdelivr.net", "/npm/friendly-challenge"),
    ("cdn.jsdelivr.net", "/npm/@friendlycaptcha/"),
];

const ANY_HOST_PATHS: [&str; 1] = ["/cdn-cgi/challenge-platform/"];

fn strip_scheme(url: &str) -> Option<&str> {
    WEB_SCHEMES.iter().find_map(|scheme| {
        let prefix = url.get(..scheme.len())?;
        prefix
            .eq_ignore_ascii_case(scheme)
            .then(|| &url[scheme.len()..])
    })
}

fn split_authority(rest: &str) -> (&str, &str) {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    (&rest[..end], &rest[end..])
}

fn host_of(authority: &str) -> &str {
    let without_userinfo = authority.rsplit('@').next().unwrap_or(authority);
    let without_port = without_userinfo
        .split(':')
        .next()
        .unwrap_or(without_userinfo);
    without_port.trim_end_matches('.')
}

fn path_of(tail: &str) -> &str {
    let end = tail.find(['?', '#']).unwrap_or(tail.len());
    &tail[..end]
}

fn within(host: &str, domain: &str) -> bool {
    if host.eq_ignore_ascii_case(domain) {
        return true;
    }
    let Some(prefix_len) = host.len().checked_sub(domain.len()) else {
        return false;
    };
    let Some((prefix, suffix)) = host.split_at_checked(prefix_len) else {
        return false;
    };
    prefix.ends_with('.') && suffix.eq_ignore_ascii_case(domain)
}

fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn captcha_host(host: &str) -> bool {
    CAPTCHA_DOMAINS.iter().any(|domain| within(host, domain))
}

fn scoped_captcha(host: &str, path: &str) -> bool {
    SCOPED_PATHS
        .iter()
        .any(|(domain, prefix)| within(host, domain) && starts_with_ignore_case(path, prefix))
}

fn first_party_challenge(path: &str) -> bool {
    ANY_HOST_PATHS
        .iter()
        .any(|prefix| starts_with_ignore_case(path, prefix))
}

pub fn exempt(url: &str) -> bool {
    let Some(rest) = strip_scheme(url) else {
        return false;
    };
    let (authority, tail) = split_authority(rest);
    let host = host_of(authority);
    if host.is_empty() {
        return false;
    }
    let path = path_of(tail);
    captcha_host(host) || scoped_captcha(host, path) || first_party_challenge(path)
}

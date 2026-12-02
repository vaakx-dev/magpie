pub fn within(host: &str, domain: &str) -> bool {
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

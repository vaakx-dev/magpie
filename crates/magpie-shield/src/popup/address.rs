use std::ops::Range;

use adblock::url_parser::parse_url;

pub(super) struct Address {
    pub url: String,
    pub lower: String,
    host: Range<usize>,
    domain_len: usize,
}

impl Address {
    pub fn web(url: &str) -> Option<Self> {
        let parsed = parse_url(url)?;
        let (host_start, host_end) = parsed.hostname_pos;
        let domain_len = parsed.domain().len();
        Some(Self {
            lower: parsed.url.to_ascii_lowercase(),
            url: parsed.url,
            host: host_start..host_end,
            domain_len,
        })
    }

    pub fn any(url: &str) -> Self {
        Self::web(url).unwrap_or_else(|| Self {
            url: url.to_owned(),
            lower: url.to_ascii_lowercase(),
            host: 0..0,
            domain_len: 0,
        })
    }

    pub fn host(&self) -> &str {
        &self.lower[self.host.clone()]
    }

    pub fn domain(&self) -> &str {
        let host = self.host();
        &host[host.len() - self.domain_len..]
    }

    pub fn host_without_suffix(&self) -> &str {
        let domain = self.domain();
        let suffix_len = domain.find('.').map_or(0, |dot| domain.len() - dot);
        let host = self.host();
        &host[..host.len() - suffix_len]
    }

    pub fn host_starts(&self) -> impl Iterator<Item = usize> + '_ {
        let start = self.host.start;
        let labels = self
            .host()
            .match_indices('.')
            .map(move |(dot, _)| start + dot + 1);
        (!self.host.is_empty())
            .then_some(start)
            .into_iter()
            .chain(labels)
    }
}

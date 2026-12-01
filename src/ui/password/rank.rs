use magpie_engine::bitwarden::{Login, Page};

pub fn ranked<'a>(mut logins: Vec<&'a Login>, page: Option<&Page>) -> Vec<&'a Login> {
    logins.sort_by_key(|login| !page.is_some_and(|page| login.matches(page)));
    logins
}

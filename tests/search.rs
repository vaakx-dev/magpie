use std::cell::Cell;

use magpie::storage::search::{Memo, SearchResult, Source};

fn result(url: &str) -> SearchResult {
    SearchResult {
        source: Source::History,
        title: String::new(),
        url: url.to_owned(),
        tab: None,
        space: None,
        score: 1.0,
    }
}

#[test]
fn palette_searches_once_per_typed_text() {
    let searches = Cell::new(0);
    let search = |text: &str| {
        searches.set(searches.get() + 1);
        vec![result(&format!("https://{text}.example/"))]
    };
    let mut memo = Memo::default();

    assert_eq!(
        memo.results("news", search),
        [result("https://news.example/")]
    );
    assert_eq!(
        memo.results("news", search),
        [result("https://news.example/")]
    );
    assert_eq!(searches.get(), 1);

    assert_eq!(
        memo.results("mail", search),
        [result("https://mail.example/")]
    );
    assert_eq!(searches.get(), 2);
}

#[test]
fn palette_searches_empty_text_the_first_time() {
    let mut memo = Memo::default();
    assert_eq!(
        memo.results("", |_| vec![result("https://recent.example/")])
            .len(),
        1
    );
}

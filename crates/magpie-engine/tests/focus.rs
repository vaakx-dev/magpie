use magpie_engine::focus::Focus;
use url::Url;

fn redirected(address: &str) -> Option<String> {
    Focus::default()
        .redirect(&Url::parse(address).unwrap())
        .map(String::from)
}

#[test]
fn shorts_redirect_keeps_the_other_query_parameters() {
    assert_eq!(
        redirected("https://www.youtube.com/shorts/abc?t=30").as_deref(),
        Some("https://www.youtube.com/watch?v=abc&t=30")
    );
    assert_eq!(
        redirected("https://m.youtube.com/shorts/abc?v=other&t=30&feature=share#top").as_deref(),
        Some("https://m.youtube.com/watch?v=abc&t=30&feature=share")
    );
}

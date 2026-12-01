use magpie_engine::tracking::{Referrer, referrer, stripped};
use url::Url;

fn strip(address: &str) -> Option<String> {
    stripped(&Url::parse(address).unwrap()).map(String::from)
}

fn sent(from: &str, to: &str) -> Referrer {
    referrer(&Url::parse(from).unwrap(), &Url::parse(to).unwrap())
}

#[test]
fn strips_tracking_tags_and_keeps_the_rest_of_the_address() {
    assert_eq!(
        strip("https://shop.example/item?id=42&utm_source=mail&utm_campaign=spring&color=red%20blue#reviews")
            .as_deref(),
        Some("https://shop.example/item?id=42&color=red%20blue#reviews")
    );
    assert_eq!(
        strip("https://news.example/story?fbclid=abc&gclid=def&msclkid=ghi").as_deref(),
        Some("https://news.example/story")
    );
    assert_eq!(
        strip("https://www.youtube.com/watch?v=dQw4w9WgXcQ&si=share123").as_deref(),
        Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
    );
    assert_eq!(
        strip("https://shop.example/item?id=42&UTM_Source=mail&utm%5Fcampaign=spring&FBCLID=abc")
            .as_deref(),
        Some("https://shop.example/item?id=42")
    );
    let untouched = [
        "https://search.example/find?q=utm_source&page=2",
        "https://docs.example/page?si=units",
        "https://plain.example/path",
        "https://youtube.com.evil.example/watch?si=kept",
        "data:text/plain,utm_source=x",
    ];
    for address in untouched {
        assert_eq!(strip(address), None, "{address}");
    }
}

#[test]
fn cross_origin_referrers_shrink_to_the_origin() {
    assert_eq!(
        sent(
            "https://mail.example/inbox/message?id=7",
            "https://cdn.other.example/pixel.gif"
        ),
        Referrer::Trim("https://mail.example/".to_owned())
    );
    assert_eq!(
        sent(
            "https://mail.example/inbox?id=7",
            "https://mail.example/api/next"
        ),
        Referrer::Keep
    );
    assert_eq!(
        sent("https://mail.example/", "https://other.example/"),
        Referrer::Keep
    );
    assert_eq!(
        sent(
            "https://mail.example:8443/inbox",
            "https://mail.example/inbox"
        ),
        Referrer::Trim("https://mail.example:8443/".to_owned())
    );
}

#[test]
fn referrers_are_dropped_when_leaving_https_for_http() {
    assert_eq!(
        sent(
            "https://mail.example/inbox?id=7",
            "http://cdn.other.example/pixel.gif"
        ),
        Referrer::Remove
    );
    assert_eq!(
        sent("https://mail.example/", "http://mail.example/"),
        Referrer::Remove
    );
    assert_eq!(
        sent("http://mail.example/inbox", "https://other.example/"),
        Referrer::Trim("http://mail.example/".to_owned())
    );
}

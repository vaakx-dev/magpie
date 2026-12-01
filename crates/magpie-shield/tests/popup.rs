use magpie_shield::{Blocker, Popups};

const SUBSCRIBED: &str = "! Title: EasyList excerpt
[Adblock Plus 2.0]
||0i0i0i0.com^$popup
||adnanny.com^$popup,third-party
||cryptokhoj.com^$popup,3p
://kaa.lt^$frame,popup,1p
/ad_pop.php?$popup
&popunder=$popup
/?zoneid=*&timeout=$popup
://ads.$popup,domain=~reddit.com|~smartnews.com
/?ref=$popup,domain=hltv.org
|about:$popup,domain=streamtape.com|voe.sx
*$popup,3p,from=fuckingfast.*|mixdrop.ag
/^https:\\/\\/[a-z]{3,5}\\.[a-z]{10,14}\\.top\\/[A-Za-z]{10,16}\\/[A-Za-z]{5,6}$/$popup,3p,to=top
||doood.cam^$popup,3p
||doood.cam^$popup,3p,badfilter
||clicks.example/Go^$popup,match-case
@@||accounts.google.com^$popup
@@||ads.twitter.com^$popup
@@||streamtape.com^$popup,domain=mixdrop.ag
||banner.example^$image
example.com##.popup-ad
";

const NEWS: &str = "https://news.example/article";

fn blocker() -> Blocker {
    Blocker::new([SUBSCRIBED.to_owned()])
}

#[test]
fn subscribed_popup_rules_block_ad_windows() {
    let blocker = blocker();
    let blocked = [
        ("https://0i0i0i0.com/landing", NEWS),
        ("https://www.adnanny.com/go?id=1", NEWS),
        ("https://cryptokhoj.com/", NEWS),
        ("https://cdn.example/ad_pop.php?z=9", NEWS),
        ("https://serve.example/x?a=1&popunder=1", NEWS),
        ("https://serve.example/?zoneid=42&timeout=5", NEWS),
        ("https://ads.network.example/click", NEWS),
        (
            "https://promo.example/?ref=abc",
            "https://www.hltv.org/matches",
        ),
        ("about:blank", "https://streamtape.com/v/abc"),
        ("https://casino.example/", "https://fuckingfast.co/file"),
        (
            "https://abcd.abcdefghijk.top/AbcdefghijKL/AbCdE",
            "https://site.example/",
        ),
        ("https://kaa.lt/ad", "https://kaa.lt/watch"),
        ("https://clicks.example/Go?id=1", NEWS),
    ];
    for (target, opener) in blocked {
        assert!(
            blocker.blocks_popup(target, opener),
            "{target} from {opener}"
        );
    }
}

#[test]
fn popup_rules_respect_their_modifiers() {
    let blocker = blocker();
    let allowed = [
        ("https://ads.reddit.com/campaign", "https://www.reddit.com/"),
        ("https://promo.example/?ref=abc", NEWS),
        ("about:blank", NEWS),
        ("https://adnanny.com/dashboard", "https://adnanny.com/"),
        ("https://cryptokhoj.com/page", "https://cryptokhoj.com/"),
        ("https://mixdrop.ag/next", "https://mixdrop.ag/e/1"),
        ("https://kaa.lt/ad", NEWS),
        (
            "https://abcd.abcdefghijk.com/AbcdefghijKL/AbCdE",
            "https://site.example/",
        ),
        ("https://doood.cam/", NEWS),
        ("https://clicks.example/go?id=1", NEWS),
        ("https://banner.example/", NEWS),
    ];
    for (target, opener) in allowed {
        assert!(
            !blocker.blocks_popup(target, opener),
            "{target} from {opener}"
        );
    }
}

#[test]
fn exceptions_override_matching_popup_rules() {
    let blocker = blocker();
    assert!(!blocker.blocks_popup("https://ads.twitter.com/login", NEWS));
    assert!(!blocker.blocks_popup("https://streamtape.com/v/1", "https://mixdrop.ag/e/1"));
    assert!(blocker.blocks_popup("https://streamtape.com/v/1", "https://fuckingfast.co/f"));
}

#[test]
fn sign_in_and_same_site_windows_stay_open() {
    let blocker = blocker();
    let allowed = [
        (
            "https://accounts.google.com/o/oauth2/v2/auth?client_id=1&redirect_uri=https://news.example/cb",
            NEWS,
        ),
        ("https://github.com/login/oauth/authorize?client_id=1", NEWS),
        ("https://appleid.apple.com/auth/authorize?client_id=1", NEWS),
        ("https://news.example/share?u=1", NEWS),
        ("https://www.youtube.com/watch?v=1", NEWS),
    ];
    for (target, opener) in allowed {
        assert!(
            !blocker.blocks_popup(target, opener),
            "{target} from {opener}"
        );
    }
}

#[test]
fn captcha_windows_and_pages_are_never_blocked() {
    let blocker =
        Blocker::new(["*$popup,domain=challenge.example\n||hcaptcha.com^$popup".to_owned()]);
    assert!(!blocker.blocks_popup("https://www.hcaptcha.com/checkbox", NEWS));
    assert!(!blocker.blocks_popup(
        "https://challenges.cloudflare.com/turnstile",
        "https://challenge.example/"
    ));
    assert!(blocker.blocks_popup("https://shop.example/", "https://challenge.example/"));
}

#[test]
fn popup_rules_survive_a_snapshot_round_trip() {
    let snapshot = blocker().serialize();
    let restored = Blocker::deserialize(&snapshot).expect("snapshot loads");
    let popups = Popups::from_snapshot(&snapshot).expect("popup rules load");
    let cases = [
        ("https://0i0i0i0.com/", NEWS, true),
        ("https://ads.twitter.com/", NEWS, false),
        ("https://doood.cam/", NEWS, false),
        ("https://news.example/next", NEWS, false),
    ];
    for (target, opener, blocked) in cases {
        assert_eq!(restored.blocks_popup(target, opener), blocked, "{target}");
        assert_eq!(popups.blocks(target, opener), blocked, "{target}");
    }
    assert!(Blocker::deserialize(b"not a snapshot").is_err());
    assert!(Popups::from_snapshot(&[0xff, 0xff, 0xff, 0xff]).is_err());
}

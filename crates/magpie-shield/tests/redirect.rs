use magpie_shield::{Decision, check, decode_data_uri, engine};

const PAGE: &str = "https://site.example/";
const MPEG_SYNC: u16 = 0xffe0;
const MP4_BOX_HEADER_BYTES: usize = 8;

const LIST_REDIRECTS: [&str; 52] = [
    "1x1.gif",
    "1x1-transparent.gif",
    "2x2.png",
    "2x2-transparent.png",
    "3x2.png",
    "32x32.png",
    "noop-0.1s.mp3",
    "noopmp3-0.1s",
    "abp-resource:blank-mp3",
    "noop-1s.mp4",
    "noopmp4-1s",
    "abp-resource:blank-mp4",
    "noop.js",
    "noopjs",
    "abp-resource:blank-js",
    "noop.txt",
    "nooptext",
    "empty",
    "noop.css",
    "noop.json",
    "noopjson",
    "noop.html",
    "noopframe",
    "noop-vast2.xml",
    "noopvast-2.0",
    "noop-vast3.xml",
    "noopvast-3.0",
    "noop-vast4.xml",
    "noopvast-4.0",
    "noop-vmap1.xml",
    "noopvmap-1.0",
    "adthrive_abd.js",
    "amazon-adsystem.com/aax2/amzn_ads.js",
    "amazon_apstag.js",
    "chartbeat.js",
    "doubleclick_instream_ad_status.js",
    "fingerprint2.js",
    "google-analytics.com/analytics.js",
    "google-analytics.com/cx/api.js",
    "google-ima3",
    "googlesyndication_adsbygoogle.js",
    "googletagmanager_gtm.js",
    "googletagservices_gpt.js",
    "hd-main.js",
    "nitropay_ads.js",
    "noeval.js",
    "fuckadblock.js-3.2.0",
    "optimizely.js",
    "outbrain-widget.js",
    "popads.net.js",
    "scorecardresearch.com/beacon.js",
    "sensors-analytics.js",
];

fn redirected(resource: &str, kind: &str) -> Vec<u8> {
    let rule = format!("||ads.example^$redirect={resource}");
    let decision = check(
        &engine([rule]),
        "https://ads.example/asset",
        PAGE,
        kind,
        "get",
    );
    let Decision::Redirect(uri) = decision else {
        panic!("{resource} is not served: {decision:?}");
    };
    decode_data_uri(&uri)
        .unwrap_or_else(|| panic!("{resource} is not a data URI"))
        .body
}

fn mpeg_frame(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && u16::from_be_bytes([bytes[0], bytes[1]]) & MPEG_SYNC == MPEG_SYNC
}

fn mp4_boxes(bytes: &[u8]) -> Vec<String> {
    let mut boxes = Vec::new();
    let mut rest = bytes;
    while rest.len() >= MP4_BOX_HEADER_BYTES {
        let size = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
        assert!(
            (MP4_BOX_HEADER_BYTES..=rest.len()).contains(&size),
            "truncated box"
        );
        boxes.push(String::from_utf8_lossy(&rest[4..8]).into_owned());
        rest = &rest[size..];
    }
    assert!(rest.is_empty(), "trailing bytes after the last box");
    boxes
}

#[test]
fn every_redirect_named_by_subscribed_lists_is_served() {
    for resource in LIST_REDIRECTS {
        redirected(resource, "script");
    }
}

#[test]
fn silent_mp3_is_a_whole_number_of_mpeg_frames() {
    let audio = redirected("noopmp3-0.1s", "media");
    let frame_bytes = (1..audio.len())
        .find(|&offset| mpeg_frame(&audio[offset..]))
        .unwrap_or(audio.len());

    assert!(mpeg_frame(&audio));
    assert_eq!(audio.len() % frame_bytes, 0);
    assert!(audio.chunks(frame_bytes).all(mpeg_frame));
}

#[test]
fn silent_mp4_is_a_complete_box_tree_with_a_movie() {
    let video = redirected("abp-resource:blank-mp4", "media");
    let boxes = mp4_boxes(&video);

    assert_eq!(boxes.first().map(String::as_str), Some("ftyp"));
    assert!(boxes.iter().any(|name| name == "moov"));
    assert!(boxes.iter().any(|name| name == "mdat"));
}

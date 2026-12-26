use magpie_engine::config::{
    Base, Blueprint, Catalog, Config, Context, Error, Ignored, Key, Layer,
};
use serde_json::{Value, json};
use url::Url;
use uuid::uuid;

fn context() -> Context {
    site_context("https://VIDEO.example:443/watch?q=a")
}

fn site_context(url: &str) -> Context {
    Context::new(
        uuid!("11111111-1111-4111-8111-111111111111"),
        Some(uuid!("22222222-2222-4222-8222-222222222222")),
        Some(&Url::parse(url).unwrap()),
    )
    .unwrap()
}

fn config(layers: Value) -> Config {
    let doc =
        json!({"kind":"magpie.config", "schema_version":1, "active_base":null, "layers":layers});
    Config::decode(&serde_json::to_vec(&doc).unwrap()).unwrap()
}

#[test]
fn boosts_match_only_the_canonical_origin_including_nondefault_ports() {
    let key = Key::Boost("33333333-3333-4333-8333-333333333333");
    let rule = json!({"state":"apply","origin":"https://video.example:8443","selector":".aside","style":"hide"});
    let mut doc = Config::default();
    let ctx = site_context("https://VIDEO.example:8443/watch");
    doc.set(&ctx, Layer::Global, key, rule.clone()).unwrap();
    let disabled = json!({"state":"disable"});
    let result = doc.resolve(&ctx, None, key, disabled.clone());
    assert_eq!((result.layer, result.value), (Layer::Global, rule));
    for url in [
        "https://video.example:443",
        "http://video.example:8443",
        "https://www.video.example:8443",
    ] {
        let result = doc.resolve(&site_context(url), None, key, disabled.clone());
        assert_eq!(result.layer, Layer::Default);
        assert_eq!(result.value, disabled);
    }
}

#[test]
fn search_rejects_unsafe_templates_without_replacing_the_provider() {
    let key = Key::Search("33333333-3333-4333-8333-333333333333");
    let ctx = context();
    let mut doc = Config::default();
    let provider = json!({"state":"use","template":"https://search.example/?q={query}"});
    doc.set(&ctx, Layer::Profile, key, provider.clone())
        .unwrap();
    for template in [
        "http://search.example/?q={query}",
        "https://search.example/",
        "https://search.example/{query}?q={query}",
        "https://user:pass@search.example/?q={query}",
        "https://search.example/?q={query}#results",
        "https://{query}.example/",
    ] {
        let entry = json!({"state":"use","template":template});
        assert!(
            matches!(
                doc.set(&ctx, Layer::Profile, key, entry),
                Err(Error::InvalidEntry)
            ),
            "{template}"
        );
    }
    assert_eq!(doc.resolve(&ctx, None, key, Value::Null).value, provider);
}

#[test]
fn invalid_higher_value_reports_why_the_lower_choice_won() {
    let doc = config(
        json!({"global":{"values":{"appearance.theme":"dark"}},"space:22222222-2222-4222-8222-222222222222":{"values":{"appearance.theme":"unknown"}}}),
    );
    let result = doc.resolve(
        &context(),
        None,
        Key::Value("appearance.theme"),
        String::from("light"),
    );
    assert_eq!(result.layer, Layer::Global);
    assert_eq!(result.value, "dark");
    assert_eq!(result.ignored, [(Layer::Space, Ignored::InvalidValue)]);
}

#[test]
fn rejected_slot_chains_do_not_leave_dangling_aliases_or_numbering_gaps() {
    let catalog = Catalog {
        slots: &["menu.print"],
        placements: &[("quick", "page.copy_url")],
        ..Catalog::default()
    };
    let rejected = "11111111-1111-4111-8111-111111111111";
    let dependent = "22222222-2222-4222-8222-222222222222";
    let kept = "33333333-3333-4333-8333-333333333333";
    let doc = config(json!({"global":{"slots":{
        (rejected):{"state":"place","surface":"quick","action":"private.action","after":null},
        (dependent):{"state":"place","surface":"quick","action":"page.copy_url","after":rejected},
        "menu.print":{"state":"place","surface":"quick","action":"page.copy_url","after":dependent},
        (kept):{"state":"place","surface":"quick","action":"page.copy_url","after":null}
    }}}));
    let bytes = Blueprint::export(&doc, &context(), Layer::Global, &catalog)
        .unwrap()
        .encode()
        .unwrap();
    let public: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        public["slots"],
        json!({"local.1":{"state":"place","surface":"quick","action":"page.copy_url","after":null}})
    );
    assert_eq!(
        Blueprint::decode(&bytes, &catalog)
            .unwrap()
            .encode()
            .unwrap(),
        bytes
    );
}

#[test]
fn explicit_defaults_stay_pinned_while_untouched_settings_upgrade() {
    let mut doc = Config::default();
    let ctx = context();
    let archive = Key::Value("archive.after_hours");
    assert_eq!(doc.resolve(&ctx, None, archive, 12).layer, Layer::Default);
    doc.set(&ctx, Layer::Global, archive, json!(12)).unwrap();
    let bytes = doc.encode().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["layers"],
        json!({"global":{"values":{"archive.after_hours":12}}})
    );
    let doc = Config::decode(&bytes).unwrap();
    assert_eq!(doc.resolve(&ctx, None, archive, 24).value, 12);
    assert_eq!(
        doc.resolve(
            &ctx,
            None,
            Key::Value("appearance.theme"),
            String::from("dark")
        )
        .value,
        "dark"
    );
}

#[test]
fn reset_reveals_each_prior_layer_and_exact_base_revision() {
    let mut doc = Config::default();
    let ctx = context();
    let base = Base::preset("preset:reading@1", br#"{"values":{"shield.enabled":true}}"#).unwrap();
    doc.select(Some(&base));
    let key = Key::Value("shield.enabled");
    let edits = [
        (Layer::Global, false),
        (Layer::Profile, true),
        (Layer::Space, false),
        (Layer::Site, true),
    ];
    for (layer, value) in edits {
        doc.set(&ctx, layer, key, json!(value)).unwrap();
    }
    let mut doc = Config::decode(&doc.encode().unwrap()).unwrap();
    for (layer, value) in edits.into_iter().rev() {
        let result = doc.resolve(&ctx, Some(&base), key, false);
        assert_eq!((result.layer, result.value), (layer, value));
        doc.reset(&ctx, layer, key).unwrap();
    }
    let result = doc.resolve(&ctx, Some(&base), key, false);
    assert_eq!((result.layer, result.value), (Layer::Blueprint, true));
    let wrong = Base::preset("preset:reading@2", br#"{}"#).unwrap();
    let missing = doc.resolve(&ctx, Some(&wrong), key, false);
    assert_eq!(missing.ignored, [(Layer::Blueprint, Ignored::MissingBase)]);
    assert_eq!(doc.active_base(), Some("preset:reading@1"));
    doc.select(None);
    let result = doc.resolve(&ctx, None, key, false);
    assert_eq!((result.layer, result.value), (Layer::Default, false));
}

#[test]
fn future_fields_and_precise_numbers_survive_edits() {
    let original = br#"{"kind":"magpie.config","schema_version":1,"active_base":null,"future":[123456789012345678901234567890.123456789],"layers":{"new:layer":{"list":[false,null]},"global":{"unknown":true,"values":{"new.key":{"extra":42}},"slots":{"menu.print":{"state":"hide","later":true}}}}}"#;
    let mut doc = Config::decode(original).unwrap();
    doc.set(
        &context(),
        Layer::Global,
        Key::Slot("menu.print"),
        json!({"state":"place","surface":"menu","after":null,"action":"page.print"}),
    )
    .unwrap();
    doc.set(
        &context(),
        Layer::Global,
        Key::Value("appearance.theme"),
        json!("light"),
    )
    .unwrap();
    let bytes = doc.encode().unwrap();
    assert!(
        std::str::from_utf8(&bytes)
            .unwrap()
            .contains("123456789012345678901234567890.123456789")
    );
    let mut expected: Value = serde_json::from_slice(original).unwrap();
    expected["layers"]["global"]["values"]["appearance.theme"] = json!("light");
    expected["layers"]["global"]["slots"]["menu.print"] =
        json!({"state":"place","surface":"menu","after":null,"action":"page.print","later":true});
    assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), expected);
}

#[test]
fn damaged_input_never_replaces_the_last_good_document() {
    let mut doc = config(
        json!({"global":{"values":{"archive.after_hours":0}},"space:22222222-2222-4222-8222-222222222222":{"values":false},"site:11111111-1111-4111-8111-111111111111:https://video.example":{"values":{"archive.after_hours":24}}}),
    );
    let snapshot = doc.encode().unwrap();
    for bytes in [
        r#"{"kind":"magpie.config""#,
        r#"{"kind":"magpie.config","schema_version":1,"active_base":null,"layers":{"future":[{"x":1,"\u0078":2}]}}"#,
        r#"{"kind":"magpie.config","schema_version":2,"active_base":null,"layers":{}}"#,
    ] {
        assert!(doc.reload(bytes.as_bytes()).is_err());
        assert_eq!(doc.encode().unwrap(), snapshot);
    }
    let ctx = context();
    let key = Key::Value("archive.after_hours");
    let before = doc.encode().unwrap();
    assert!(matches!(
        doc.set(&ctx, Layer::Space, key, json!(12)),
        Err(Error::InvalidSection)
    ));
    assert_eq!(doc.encode().unwrap(), before);
    let result = doc.resolve(&ctx, None, key, 12);
    assert_eq!((result.layer, result.value), (Layer::Global, 0));
    assert_eq!(
        result.ignored,
        [
            (Layer::Space, Ignored::InvalidSection),
            (Layer::Site, Ignored::OutsideScope)
        ]
    );
}

#[test]
fn public_recipe_rebuilds_nested_fields_and_applies_only_reviewed_choices() {
    let catalog = Catalog {
        palettes: &["dawn"],
        slots: &["menu.print"],
        placements: &[("quick", "page.copy_url")],
        bindings: &[
            ("gesture:page:swipe_down", "page.reader"),
            ("key:browser:Primary+R", "page.reload"),
        ],
        boost_packs: &["public.readability"],
        search_providers: &["public.duckduckgo"],
    };
    let private = json!({
        "history":["CANARY"],"cookies":"CANARY","passwords":"CANARY",
        "values":{"appearance.theme":"dark","appearance.palette":"CANARY","shield.enabled":false,"chrome.sidebar_side":"left","history":"CANARY"},
        "slots":{"33333333-3333-4333-8333-333333333333":{"state":"place","surface":"quick","after":null,"action":"page.copy_url","secret":"CANARY"},"menu.print":{"state":"place","surface":"quick","after":"33333333-3333-4333-8333-333333333333","action":"page.copy_url"},"canary":{"state":"hide"}},
        "bindings":{"gesture:page:swipe_down":{"state":"unbind","password":"CANARY"},"key:browser:Primary+R":{"state":"bind","action":"page.reload","meta":"CANARY"},"key:browser:CANARY":{"state":"unbind"}},
        "boosts":{"one":{"selector":"CANARY"}},"search":{"one":{"template":"CANARY"}},
        "boost_packs":["public.readability","CANARY"],"search_providers":["CANARY","public.duckduckgo"]
    });
    let ctx = context();
    let doc = config(json!({"global":private}));
    let bytes = Blueprint::export(&doc, &ctx, Layer::Global, &catalog)
        .unwrap()
        .encode()
        .unwrap();
    let expected = json!({"kind":"magpie.blueprint","schema_version":1,"values":{"appearance.theme":"dark","chrome.sidebar_side":"left"},"slots":{"local.1":{"state":"place","surface":"quick","after":null,"action":"page.copy_url"},"menu.print":{"state":"place","surface":"quick","after":"local.1","action":"page.copy_url"}},"bindings":{"gesture:page:swipe_down":{"state":"unbind"},"key:browser:Primary+R":{"state":"bind","action":"page.reload"}},"boost_packs":["public.readability"],"search_providers":["public.duckduckgo"]});
    assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), expected);
    let mut import = private;
    import["kind"] = json!("magpie.blueprint");
    import["schema_version"] = json!(1);
    let recipe = Blueprint::decode(&serde_json::to_vec(&import).unwrap(), &catalog).unwrap();
    assert_eq!(recipe.encode().unwrap(), bytes);
    let base = recipe
        .as_base("blueprint:44444444-4444-4444-8444-444444444444@1")
        .unwrap();
    let mut clean = Config::default();
    clean.select(Some(&base));
    assert_eq!(
        clean
            .resolve(
                &ctx,
                Some(&base),
                Key::Value("appearance.theme"),
                String::from("light")
            )
            .value,
        "dark"
    );
    assert!(
        clean
            .resolve(&ctx, Some(&base), Key::Value("shield.enabled"), true)
            .value
    );
}

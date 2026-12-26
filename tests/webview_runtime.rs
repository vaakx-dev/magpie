use magpie::{
    config::Language,
    webview::runtime::{AUTOPLAY_POLICY_ARGUMENT, environment_options},
};
use windows::{Win32::System::Com::CoTaskMemFree, core::PWSTR};

fn read_pwstr(read: impl FnOnce(&mut PWSTR) -> windows::core::Result<()>) -> String {
    let mut raw = PWSTR::null();
    read(&mut raw).unwrap();
    let value = unsafe { raw.to_string() }.unwrap();
    unsafe { CoTaskMemFree(Some(raw.as_ptr().cast())) };
    value
}

#[test]
fn webview_environment_options_enforce_user_activation_autoplay_policy() {
    let options = environment_options(Language::System);
    let args = read_pwstr(|raw| unsafe { options.AdditionalBrowserArguments(raw) });
    assert!(
        args.split_whitespace()
            .any(|arg| arg == AUTOPLAY_POLICY_ARGUMENT),
        "expected {AUTOPLAY_POLICY_ARGUMENT} in `{args}`"
    );

    let french = environment_options(Language::French);
    let french_args = read_pwstr(|raw| unsafe { french.AdditionalBrowserArguments(raw) });
    let language = read_pwstr(|raw| unsafe { french.Language(raw) });
    assert!(
        french_args
            .split_whitespace()
            .any(|arg| arg == AUTOPLAY_POLICY_ARGUMENT)
    );
    assert_eq!(language, "fr-FR");
}

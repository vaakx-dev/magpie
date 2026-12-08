mod address;
mod backup;
mod focus;
pub mod guard;
mod import;
mod java;
mod popup;
mod sponsorblock;
mod update;
mod vault;

use std::{
    path::{Path, PathBuf},
    ptr::null_mut,
};

use jni::{
    JNIEnv,
    objects::{JByteArray, JClass, JString},
    sys::{JNI_FALSE, jboolean, jbyteArray, jstring},
};
use magpie_engine::{
    bitwarden::{DeleteMode, NewLogin},
    blocker::{CustomFilters, snapshot},
    sponsorblock::Bridge,
};

const FILTERS_FOLDER: &str = "filters";
const BITWARDEN_FOLDER: &str = "bitwarden";

fn filters(
    env: &mut JNIEnv,
    data_dir: &JString,
    snapshot: fn(&Path) -> Option<Vec<u8>>,
) -> jbyteArray {
    java::text(env, data_dir)
        .and_then(|data_dir| snapshot(&PathBuf::from(data_dir).join(FILTERS_FOLDER)))
        .inspect(|snapshot| popup::adopt(snapshot))
        .map_or(null_mut(), |snapshot| java::bytes(env, &snapshot))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_cleanUrl<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    url: JString<'local>,
    strip_tracking: jboolean,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(url) = java::text(&mut env, &url) else {
            return null_mut();
        };
        let clean = match java::truth(strip_tracking) {
            true => address::without_trackers(&url),
            false => url,
        };
        java::string(&mut env, &clean)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_focusScript<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    blocked: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(blocked) = java::text(&mut env, &blocked) else {
            return null_mut();
        };
        java::string(&mut env, &focus::rules(&blocked).script())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_focusUpdate<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    blocked: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(blocked) = java::text(&mut env, &blocked) else {
            return null_mut();
        };
        java::string(&mut env, &focus::rules(&blocked).update())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_focusRedirect<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    blocked: JString<'local>,
    url: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(blocked), Some(url)) =
            (java::text(&mut env, &blocked), java::text(&mut env, &url))
        else {
            return null_mut();
        };
        focus::redirect(&focus::rules(&blocked), &url)
            .map_or(null_mut(), |watch| java::string(&mut env, &watch))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_sponsorBlockScript<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        java::string(&mut env, Bridge::GeckoView.script())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_sponsorBlockView<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    config: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(config) = java::text(&mut env, &config) else {
            return null_mut();
        };
        java::string(&mut env, &sponsorblock::view(&config))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_sponsorBlockSwitch<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    config: JString<'local>,
    key: JString<'local>,
    on: jboolean,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(config), Some(key)) = (java::text(&mut env, &config), java::text(&mut env, &key))
        else {
            return null_mut();
        };
        java::string(
            &mut env,
            &sponsorblock::switched(&config, &key, java::truth(on)),
        )
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_sponsorBlockResume<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    config: JString<'local>,
    channel: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(config), Some(channel)) = (
            java::text(&mut env, &config),
            java::text(&mut env, &channel),
        ) else {
            return null_mut();
        };
        java::string(&mut env, &sponsorblock::resumed(&config, &channel))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_sponsorBlockAnswer<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    config: JString<'local>,
    request: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(config), Some(request)) = (
            java::text(&mut env, &config),
            java::text(&mut env, &request),
        ) else {
            return null_mut();
        };
        match sponsorblock::answer(&config, &request) {
            Some(reply) => java::string(&mut env, &reply),
            None => null_mut(),
        }
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_cachedFilters<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
) -> jbyteArray {
    guard::call(null_mut(), || {
        filters(&mut env, &data_dir, snapshot::cached)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_refreshedFilters<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
) -> jbyteArray {
    guard::call(null_mut(), || {
        filters(&mut env, &data_dir, snapshot::refreshed)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_blocksPopup<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    target: JString<'local>,
    opener: JString<'local>,
) -> jboolean {
    guard::call(JNI_FALSE, || {
        let blocked = match (java::text(&mut env, &target), java::text(&mut env, &opener)) {
            (Some(target), Some(opener)) => popup::blocks(&target, &opener),
            _ => false,
        };
        java::boolean(blocked)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_init<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
) {
    guard::call((), || {
        let Some(data_dir) = java::text(&mut env, &data_dir) else {
            return;
        };
        vault::locate(PathBuf::from(data_dir).join(BITWARDEN_FOLDER));
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenStatus<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard::call(null_mut(), || java::string(&mut env, &vault::status()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenSignIn<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    server: JString<'local>,
    email: JString<'local>,
    password: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(server), Some(email), Some(password)) = (
            java::text(&mut env, &server),
            java::text(&mut env, &email),
            java::text(&mut env, &password),
        ) else {
            return null_mut();
        };
        java::string(&mut env, &vault::sign_in(&server, &email, &password))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenAnswer<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    method: JString<'local>,
    code: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(method), Some(code)) =
            (java::text(&mut env, &method), java::text(&mut env, &code))
        else {
            return null_mut();
        };
        java::string(&mut env, &vault::answer(&method, &code))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenSendEmailCode<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        java::string(&mut env, &vault::send_email_code())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenUnlock<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    password: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(password) = java::text(&mut env, &password) else {
            return null_mut();
        };
        java::string(&mut env, &vault::unlock(&password))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenLock<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard::call(null_mut(), || java::string(&mut env, &vault::lock()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenSignOut<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard::call(null_mut(), || java::string(&mut env, &vault::sign_out()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenKey<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jbyteArray {
    guard::call(null_mut(), || {
        vault::key().map_or(null_mut(), |key| java::bytes(&mut env, &key))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenUnlockWithKey<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    key: JByteArray<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(key) = java::secret(&mut env, &key) else {
            return null_mut();
        };
        java::string(&mut env, &vault::unlock_with_key(&key))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenMatches<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    url: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(url) = java::text(&mut env, &url) else {
            return null_mut();
        };
        java::string(&mut env, &vault::matches(&url))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenSearch<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    query: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(query) = java::text(&mut env, &query) else {
            return null_mut();
        };
        java::string(&mut env, &vault::search(&query))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenSync<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard::call(null_mut(), || java::string(&mut env, &vault::sync()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenCreateLogin<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    name: JString<'local>,
    username: JString<'local>,
    password: JString<'local>,
    uri: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(name), Some(username), Some(password), Some(uri)) = (
            java::text(&mut env, &name),
            java::text(&mut env, &username),
            java::text(&mut env, &password),
            java::text(&mut env, &uri),
        ) else {
            return null_mut();
        };
        let login = NewLogin {
            name: &name,
            username: &username,
            password: &password,
            uri: &uri,
        };
        java::string(&mut env, &vault::create(&login))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenChangePassword<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    id: JString<'local>,
    password: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(id), Some(password)) =
            (java::text(&mut env, &id), java::text(&mut env, &password))
        else {
            return null_mut();
        };
        java::string(&mut env, &vault::change_password(&id, &password))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenTotp<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    secret: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(secret) = java::text(&mut env, &secret) else {
            return null_mut();
        };
        java::string(&mut env, &vault::totp(&secret))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_updateDue<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
) -> jboolean {
    guard::call(JNI_FALSE, || {
        let due = java::text(&mut env, &data_dir)
            .is_some_and(|data_dir| update::due(Path::new(&data_dir)));
        java::boolean(due)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_updateCheck<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
    version: JString<'local>,
    abis: JString<'local>,
    channel: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let (Some(data_dir), Some(version), Some(abis), Some(channel)) = (
            java::text(&mut env, &data_dir),
            java::text(&mut env, &version),
            java::text(&mut env, &abis),
            java::text(&mut env, &channel),
        ) else {
            return null_mut();
        };
        java::string(
            &mut env,
            &update::latest(Path::new(&data_dir), &version, &abis, &channel),
        )
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_filtersRefreshWithCustom<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
    custom_json: JString<'local>,
) -> jbyteArray {
    guard::call(null_mut(), || {
        let (Some(data_dir), Some(custom_json)) = (
            java::text(&mut env, &data_dir),
            java::text(&mut env, &custom_json),
        ) else {
            return null_mut();
        };
        let custom: CustomFilters = serde_json::from_str(&custom_json).unwrap_or_default();
        snapshot::refreshed_with_custom(&PathBuf::from(data_dir).join(FILTERS_FOLDER), &custom)
            .inspect(|bytes| popup::adopt(bytes))
            .map_or(null_mut(), |bytes| java::bytes(&mut env, &bytes))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_filtersRebuildWithCustom<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
    custom_json: JString<'local>,
) -> jbyteArray {
    guard::call(null_mut(), || {
        let (Some(data_dir), Some(custom_json)) = (
            java::text(&mut env, &data_dir),
            java::text(&mut env, &custom_json),
        ) else {
            return null_mut();
        };
        let custom: CustomFilters = serde_json::from_str(&custom_json).unwrap_or_default();
        let bytes =
            snapshot::rebuild_with_custom(&PathBuf::from(data_dir).join(FILTERS_FOLDER), &custom);
        popup::adopt(&bytes);
        java::bytes(&mut env, &bytes)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_bitwardenDeleteLogin<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    id: JString<'local>,
    permanent: jboolean,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(id) = java::text(&mut env, &id) else {
            return null_mut();
        };
        let mode = match java::truth(permanent) {
            true => DeleteMode::Permanent,
            false => DeleteMode::Trash,
        };
        java::string(&mut env, &vault::delete(&id, mode))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_importCsvPasswords<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    csv: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(csv) = java::text(&mut env, &csv) else {
            return null_mut();
        };
        java::string(&mut env, &import::csv_passwords(&csv))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_importBookmarksHtml<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    html: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(html) = java::text(&mut env, &html) else {
            return null_mut();
        };
        java::string(&mut env, &import::import_bookmarks_html(&html))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_exportBookmarksHtml<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    items_json: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(items_json) = java::text(&mut env, &items_json) else {
            return null_mut();
        };
        import::export_bookmarks_html(&items_json)
            .map_or(null_mut(), |html| java::string(&mut env, &html))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_backupParse<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    json: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(json) = java::text(&mut env, &json) else {
            return null_mut();
        };
        java::string(&mut env, &backup::parse(&json))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_magpie_browser_core_MagpieCore_backupSerialize<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    backup_json: JString<'local>,
) -> jstring {
    guard::call(null_mut(), || {
        let Some(backup_json) = java::text(&mut env, &backup_json) else {
            return null_mut();
        };
        java::string(&mut env, &backup::serialize(&backup_json))
    })
}

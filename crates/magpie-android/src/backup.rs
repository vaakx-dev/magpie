use magpie_engine::backup::CrossPlatformBackup;
use serde::Serialize;

#[derive(Serialize)]
#[serde(untagged)]
enum Reply<T> {
    Done(T),
    Failed { error: String },
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("backup replies serialize")
}

pub fn parse(input: &str) -> String {
    match CrossPlatformBackup::parse(input) {
        Ok(backup) => json(&Reply::Done(backup)),
        Err(error) => json(&Reply::<CrossPlatformBackup>::Failed {
            error: error.to_string(),
        }),
    }
}

pub fn serialize(input: &str) -> String {
    match CrossPlatformBackup::parse(input).and_then(|backup| backup.to_json_pretty()) {
        Ok(pretty) => pretty,
        Err(error) => json(&Reply::<String>::Failed {
            error: error.to_string(),
        }),
    }
}

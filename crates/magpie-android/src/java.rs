use std::ptr::null_mut;

use jni::{
    JNIEnv,
    errors::Result,
    objects::{JByteArray, JString},
    sys::{JNI_FALSE, JNI_TRUE, jboolean, jbyteArray, jstring},
};
use zeroize::Zeroizing;

fn settled<T>(env: &mut JNIEnv, result: Result<T>) -> Option<T> {
    if result.is_err() {
        env.exception_clear().ok();
    }
    result.ok()
}

pub fn text(env: &mut JNIEnv, value: &JString) -> Option<String> {
    let text = env.get_string(value).map(String::from);
    settled(env, text)
}

pub fn string(env: &mut JNIEnv, value: &str) -> jstring {
    let string = env.new_string(value).map(|string| string.into_raw());
    settled(env, string).unwrap_or(null_mut())
}

pub fn bytes(env: &mut JNIEnv, value: &[u8]) -> jbyteArray {
    let array = env
        .byte_array_from_slice(value)
        .map(|array| array.into_raw());
    settled(env, array).unwrap_or(null_mut())
}

pub fn secret(env: &mut JNIEnv, value: &JByteArray) -> Option<Zeroizing<Vec<u8>>> {
    let secret = env.convert_byte_array(value).map(Zeroizing::new);
    settled(env, secret)
}

pub fn truth(value: jboolean) -> bool {
    value == JNI_TRUE
}

pub fn boolean(value: bool) -> jboolean {
    match value {
        true => JNI_TRUE,
        false => JNI_FALSE,
    }
}

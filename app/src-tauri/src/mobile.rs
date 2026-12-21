#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MobileInfo {
    pub(crate) platform: &'static str,
    pub(crate) is_mobile: bool,
    pub(crate) ffmpeg_supported: bool,
}

#[tauri::command]
pub(crate) fn get_mobile_info() -> MobileInfo {
    MobileInfo {
        platform: if cfg!(target_os = "android") {
            "android"
        } else if cfg!(target_os = "ios") {
            "ios"
        } else {
            "desktop"
        },
        is_mobile: cfg!(target_os = "android") || cfg!(target_os = "ios"),
        ffmpeg_supported: cfg!(all(target_os = "linux", not(target_os = "android")))
            || cfg!(target_os = "windows")
            || cfg!(target_os = "macos"),
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MobileInfo {
    pub(crate) platform: &'static str,
    pub(crate) is_mobile: bool,
    pub(crate) ffmpeg_supported: bool,
    pub(crate) native_media_supported: bool,
    pub(crate) project_export_supported: bool,
    pub(crate) ai_models_supported: bool,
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
        native_media_supported: cfg!(target_os = "android") || cfg!(target_os = "ios"),
        project_export_supported: cfg!(not(any(target_os = "android", target_os = "ios"))),
        ai_models_supported: cfg!(not(any(target_os = "android", target_os = "ios"))),
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MobilePaths {
    pub(crate) app_data: String,
    pub(crate) cache: String,
    pub(crate) temp: String,
}

#[tauri::command]
pub(crate) fn get_mobile_paths(app: tauri::AppHandle) -> Result<MobilePaths, String> {
    use tauri::Manager;

    let path = app.path();
    let app_data = path
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .to_string_lossy()
        .to_string();
    let cache = path
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .to_string_lossy()
        .to_string();
    let temp = path
        .temp_dir()
        .map_err(|error| error.to_string())?
        .to_string_lossy()
        .to_string();

    Ok(MobilePaths {
        app_data,
        cache,
        temp,
    })
}

pub(crate) fn mobile_media_unavailable(feature: &str) -> String {
    format!(
        "{feature} is not available in the mobile build yet; Android and iOS native media integration is required"
    )
}

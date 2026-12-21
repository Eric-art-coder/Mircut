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
        ai_models_supported: true,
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

pub(crate) fn execute_ffmpeg(
    app: Option<&tauri::AppHandle>,
    arguments: Vec<String>,
) -> Result<(), String> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        use tauri_plugin_veditor_mobile_media::MobileMediaExt;
        let app = app.ok_or_else(|| "Mobile FFmpeg requires an application handle".to_string())?;
        let response = app
            .mobile_media()
            .execute_ffmpeg(arguments)
            .map_err(|error| error.to_string())?;
        if response.return_code == Some(0) {
            Ok(())
        } else {
            Err(format!(
                "FFmpeg failed with exit code {:?}: {}",
                response.return_code, response.output
            ))
        }
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = app;
        let output = std::process::Command::new("ffmpeg")
            .args(arguments)
            .output()
            .map_err(|error| format!("Failed to start FFmpeg: {error}"))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "FFmpeg failed with exit code {:?}: {}",
                output.status.code(),
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }
}

pub(crate) fn probe_media(
    app: Option<&tauri::AppHandle>,
    path: &str,
) -> Result<veditor_media::MediaInfo, String> {
    let path = stage_media(app, path)?;
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        use tauri_plugin_veditor_mobile_media::MobileMediaExt;
        let args = vec![
            "-v".into(),
            "error".into(),
            "-print_format".into(),
            "json".into(),
            "-show_format".into(),
            "-show_streams".into(),
            path.clone(),
        ];
        let app = app.ok_or_else(|| "Mobile FFprobe requires an application handle".to_string())?;
        let response = app
            .mobile_media()
            .execute_ffprobe(args)
            .map_err(|error| error.to_string())?;
        if response.return_code != Some(0) {
            return Err(format!("FFprobe failed: {}", response.output));
        }
        serde_json::from_str(&response.output)
            .map_err(|error| format!("Failed to parse FFprobe output: {error}"))
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = app;
        veditor_media::probe(std::path::Path::new(&path)).map_err(|error| error.to_string())
    }
}

pub(crate) fn stage_media(app: Option<&tauri::AppHandle>, path: &str) -> Result<String, String> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        use tauri::Manager;
        use tauri_plugin_veditor_mobile_media::{MobileMediaExt, StageMediaRequest};
        let app =
            app.ok_or_else(|| "Mobile media import requires an application handle".to_string())?;
        let output_directory = app
            .path()
            .app_data_dir()
            .map_err(|error| error.to_string())?
            .join("media");
        std::fs::create_dir_all(&output_directory).map_err(|error| error.to_string())?;
        let source = std::path::Path::new(path);
        if source.starts_with(&output_directory) && source.is_file() {
            return Ok(path.to_string());
        }
        app.mobile_media()
            .stage_media(StageMediaRequest {
                source_path: path.to_string(),
                output_directory: output_directory.to_string_lossy().into_owned(),
                file_key: format!("media_{:016x}", crate::util::uuid_of(path)),
            })
            .map(|response| response.path)
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = app;
        Ok(path.to_string())
    }
}

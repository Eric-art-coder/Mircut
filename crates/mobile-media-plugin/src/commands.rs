#[cfg(any(target_os = "android", target_os = "ios"))]
use crate::MobileMediaExt;
use crate::{ExecuteRequest, ExecuteResponse};
use tauri::{AppHandle, Runtime};

#[tauri::command]
pub async fn execute_ffmpeg<R: Runtime>(
    _app: AppHandle<R>,
    request: ExecuteRequest,
) -> Result<ExecuteResponse, String> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        _app.mobile_media()
            .execute_ffmpeg(request.arguments)
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        execute_process("ffmpeg", request.arguments)
    }
}

#[tauri::command]
pub async fn execute_ffprobe<R: Runtime>(
    _app: AppHandle<R>,
    request: ExecuteRequest,
) -> Result<ExecuteResponse, String> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        _app.mobile_media()
            .execute_ffprobe(request.arguments)
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        execute_process("ffprobe", request.arguments)
    }
}

#[tauri::command]
pub async fn cancel<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        app.mobile_media()
            .cancel()
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = app;
        Err("Mobile FFmpeg cancellation is only available in mobile builds".into())
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn execute_process(binary: &str, arguments: Vec<String>) -> Result<ExecuteResponse, String> {
    let output = std::process::Command::new(binary)
        .args(arguments)
        .output()
        .map_err(|error| format!("Failed to start {binary}: {error}"))?;
    let output_text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(ExecuteResponse {
        return_code: output.status.code(),
        output: output_text,
    })
}

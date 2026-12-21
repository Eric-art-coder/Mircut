use tauri::{plugin::Builder, Manager, Runtime};

mod commands;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod mobile;
mod models;

pub use models::{
    ExecuteRequest, ExecuteResponse, SaveExportRequest, SaveExportResponse, StageMediaRequest,
    StageMediaResponse, SynthesizeSpeechRequest, SynthesizeSpeechResponse, TtsVoice,
    TtsVoicesResponse,
};

pub trait MobileMediaExt<R: Runtime> {
    fn mobile_media(&self) -> tauri::State<'_, MobileMedia<R>>;
}

pub struct MobileMedia<R: Runtime> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    handle: tauri::plugin::PluginHandle<R>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    _runtime: std::marker::PhantomData<fn() -> R>,
}

impl<R: Runtime, T: Manager<R>> MobileMediaExt<R> for T {
    fn mobile_media(&self) -> tauri::State<'_, MobileMedia<R>> {
        self.state::<MobileMedia<R>>()
    }
}

impl<R: Runtime> MobileMedia<R> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn execute_ffmpeg(&self, arguments: Vec<String>) -> anyhow::Result<ExecuteResponse> {
        self.handle
            .run_mobile_plugin("executeFfmpeg", ExecuteRequest { arguments })
            .map_err(Into::into)
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn execute_ffprobe(&self, arguments: Vec<String>) -> anyhow::Result<ExecuteResponse> {
        self.handle
            .run_mobile_plugin("executeFfprobe", ExecuteRequest { arguments })
            .map_err(Into::into)
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn cancel(&self) -> anyhow::Result<()> {
        self.handle
            .run_mobile_plugin::<serde_json::Value>("cancel", serde_json::Value::Null)
            .map(|_| ())
            .map_err(Into::into)
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn list_tts_voices(&self) -> anyhow::Result<Vec<TtsVoice>> {
        self.handle
            .run_mobile_plugin::<TtsVoicesResponse>("listTtsVoices", serde_json::Value::Null)
            .map(|response| response.voices)
            .map_err(Into::into)
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn synthesize_speech(
        &self,
        request: SynthesizeSpeechRequest,
    ) -> anyhow::Result<SynthesizeSpeechResponse> {
        self.handle
            .run_mobile_plugin("synthesizeSpeech", request)
            .map_err(Into::into)
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn stage_media(&self, request: StageMediaRequest) -> anyhow::Result<StageMediaResponse> {
        self.handle
            .run_mobile_plugin("stageMedia", request)
            .map_err(Into::into)
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn save_export(&self, request: SaveExportRequest) -> anyhow::Result<SaveExportResponse> {
        self.handle
            .run_mobile_plugin("saveExport", request)
            .map_err(Into::into)
    }
}

pub fn init<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    Builder::new("veditor-mobile-media")
        .invoke_handler(tauri::generate_handler![
            commands::execute_ffmpeg,
            commands::execute_ffprobe,
            commands::cancel
        ])
        .setup(|app, api| {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            app.manage(mobile::init(app, api)?);
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            let _ = (app, api);
            Ok(())
        })
        .build()
}

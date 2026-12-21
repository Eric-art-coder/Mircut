use crate::MobileMedia;
use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

const ANDROID_PLUGIN_ID: &str = "com.veditor.mobilemedia";

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_veditor_mobile_media);

pub(crate) fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> tauri::Result<crate::MobileMedia<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin(ANDROID_PLUGIN_ID, "VeditorMobileMediaPlugin")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_veditor_mobile_media)?;
    Ok(MobileMedia { handle })
}

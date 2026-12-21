fn main() {
    tauri_plugin::Builder::new(&["execute_ffmpeg", "execute_ffprobe", "cancel", "save_export"])
        .android_path("android")
        .ios_path("ios")
        .try_build()
        .expect("failed to build VEditor mobile media plugin");
}

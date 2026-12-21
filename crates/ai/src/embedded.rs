//! 内置 whisper 引擎(whisper-rs 进程内推理):
//! 引擎直接编译进应用二进制,无需用户安装 whisper-cli。
//! 输入媒体经 FFmpeg/FFmpegKit 转为 16kHz 单声道 wav,再逐样本推理。

use crate::{Transcriber, TranscriptSegment};
use anyhow::{anyhow, Context};
use std::path::{Path, PathBuf};

/// 内置 whisper 引擎(仅需要一个 ggml 模型文件)。
pub struct WhisperEmbedded {
    pub model_path: PathBuf,
    pub language: String,
}

impl WhisperEmbedded {
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            language: "auto".into(),
        }
    }

    pub fn is_available(&self) -> bool {
        self.model_path.exists()
    }

    /// 媒体文件 → 16kHz 单声道 wav(ffmpeg;whisper 要求 16k PCM)。
    fn to_wav16(&self, media: &Path) -> Result<PathBuf, anyhow::Error> {
        let out = std::env::temp_dir().join(format!(
            "veditor-embed-{}.wav",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        ));
        let ok = std::process::Command::new("ffmpeg")
            .args(["-y", "-v", "error", "-i"])
            .arg(media)
            .args(["-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le"])
            .arg(&out)
            .status()
            .map(|st| st.success())
            .context("启动 ffmpeg 失败")?;
        anyhow::ensure!(ok && out.exists(), "音频转换失败(ffmpeg)");
        Ok(out)
    }
}

impl WhisperEmbedded {
    /// 带进度回调的转写(whisper-rs 进度 0-100 经通道送出;推理在调用线程阻塞)。
    pub fn transcribe_with_progress(
        &mut self,
        media: &Path,
        progress: std::sync::mpsc::Sender<i32>,
    ) -> Result<Vec<TranscriptSegment>, anyhow::Error> {
        self.transcribe_impl(media, Some(progress))
    }

    pub fn transcribe_wav_with_progress(
        &mut self,
        wav: &Path,
        progress: std::sync::mpsc::Sender<i32>,
    ) -> Result<Vec<TranscriptSegment>, anyhow::Error> {
        self.transcribe_wav_impl(wav, Some(progress))
    }

    pub fn transcribe_wav(&mut self, wav: &Path) -> Result<Vec<TranscriptSegment>, anyhow::Error> {
        self.transcribe_wav_impl(wav, None)
    }
}

impl Transcriber for WhisperEmbedded {
    fn transcribe(&mut self, media: &Path) -> Result<Vec<TranscriptSegment>, anyhow::Error> {
        self.transcribe_impl(media, None)
    }
}

impl WhisperEmbedded {
    fn transcribe_impl(
        &mut self,
        media: &Path,
        progress_tx: Option<std::sync::mpsc::Sender<i32>>,
    ) -> Result<Vec<TranscriptSegment>, anyhow::Error> {
        if !self.is_available() {
            return Err(anyhow!("模型文件不存在: {}", self.model_path.display()));
        }
        let wav = self.to_wav16(media)?;
        let result = self.transcribe_wav_impl(&wav, progress_tx);
        let _ = std::fs::remove_file(&wav);
        result
    }

    fn transcribe_wav_impl(
        &mut self,
        wav: &Path,
        progress_tx: Option<std::sync::mpsc::Sender<i32>>,
    ) -> Result<Vec<TranscriptSegment>, anyhow::Error> {
        use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

        if !self.is_available() {
            return Err(anyhow!("模型文件不存在: {}", self.model_path.display()));
        }
        let mut reader = hound::WavReader::open(wav).context("读取 wav 失败")?;
        let spec = reader.spec();
        anyhow::ensure!(
            spec.sample_rate == 16_000
                && spec.channels == 1
                && spec.sample_format == hound::SampleFormat::Int
                && spec.bits_per_sample == 16,
            "Whisper 输入必须是 16kHz 单声道 16-bit PCM WAV"
        );
        let orig = reader.samples::<i16>().collect::<Result<Vec<_>, _>>()?;
        if orig.is_empty() {
            return Ok(Vec::new());
        }
        let mut samples = vec![0.0f32; orig.len()];
        let _ = whisper_rs::convert_integer_to_float_audio(&orig, &mut samples);

        let ctx = WhisperContext::new_with_params(
            self.model_path.to_string_lossy().as_ref(),
            WhisperContextParameters::default(),
        )
        .context("加载 whisper 模型失败")?;
        let mut state = ctx.create_state().context("创建推理状态失败")?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(if self.language == "auto" {
            None
        } else {
            Some(self.language.as_str())
        });
        // 进度回调:whisper-rs 0-100 经通道送调用方(FFI 回调内不能阻塞,仅 send)
        if let Some(tx) = progress_tx {
            params.set_progress_callback_safe(move |p: i32| {
                let _ = tx.send(p);
            });
        }
        params.set_print_progress(false);
        params.set_print_special(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        state.full(params, &samples).context("whisper 推理失败")?;

        let mut out = Vec::new();
        let n = state.full_n_segments().context("读取段数失败")?;
        for i in 0..n {
            let text = state
                .full_get_segment_text(i)
                .context("读取转写文本失败")?
                .trim()
                .to_string();
            if text.is_empty() {
                continue;
            }
            // 时间戳单位:厘秒(×10ms)
            out.push(TranscriptSegment {
                start_secs: state.full_get_segment_t0(i).unwrap_or(0) as f64 / 100.0,
                end_secs: state.full_get_segment_t1(i).unwrap_or(0) as f64 / 100.0,
                text,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcribe_wav_rejects_audio_with_wrong_sample_rate() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir();
        let wav_path = dir.join(format!("veditor-whisper-test-{nonce}.wav"));
        let model_path = dir.join(format!("veditor-whisper-test-{nonce}.bin"));
        std::fs::write(&model_path, []).unwrap();
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&wav_path, spec).unwrap();
        writer.write_sample(0i16).unwrap();
        writer.finalize().unwrap();

        let mut whisper = WhisperEmbedded::new(&model_path);
        let error = whisper.transcribe_wav(&wav_path).unwrap_err();
        assert!(error.to_string().contains("16kHz 单声道 16-bit PCM WAV"));

        let _ = std::fs::remove_file(wav_path);
        let _ = std::fs::remove_file(model_path);
    }
}

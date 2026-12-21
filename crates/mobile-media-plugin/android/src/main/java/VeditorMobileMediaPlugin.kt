package com.veditor.mobilemedia

import android.app.Activity
import android.os.Bundle
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.arthenica.ffmpegkit.FFmpegKit
import com.arthenica.ffmpegkit.FFprobeKit
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.net.Uri
import android.content.ContentValues
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.provider.OpenableColumns
import java.io.File
import java.io.FileInputStream
import java.util.concurrent.atomic.AtomicBoolean

@InvokeArg
class ExecuteArgs {
    var arguments: Array<String> = emptyArray()
}

@InvokeArg
class SynthesizeSpeechArgs {
    var text: String = ""
    var outputPath: String = ""
    var voice: String? = null
}

@InvokeArg
class StageMediaArgs {
    var sourcePath: String = ""
    var outputDirectory: String = ""
    var fileKey: String = ""
}

@InvokeArg
class SaveExportArgs {
    var outputPath: String = ""
    var displayName: String = ""
}

@TauriPlugin
class VeditorMobileMediaPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun executeFfmpeg(invoke: Invoke) {
        val args = invoke.parseArgs(ExecuteArgs::class.java)
        FFmpegKit.executeWithArgumentsAsync(args.arguments) { session ->
            val result = JSObject()
            result.put("returnCode", session.returnCode?.value)
            result.put("output", session.output.orEmpty())
            invoke.resolve(result)
        }
    }

    @Command
    fun executeFfprobe(invoke: Invoke) {
        val args = invoke.parseArgs(ExecuteArgs::class.java)
        FFprobeKit.executeWithArgumentsAsync(args.arguments) { session ->
            val result = JSObject()
            result.put("returnCode", session.returnCode?.value)
            result.put("output", session.output.orEmpty())
            invoke.resolve(result)
        }
    }

    @Command
    fun cancel(invoke: Invoke) {
        FFmpegKit.cancel()
        invoke.resolve(JSObject())
    }

    @Command
    fun stageMedia(invoke: Invoke) {
        val args = invoke.parseArgs(StageMediaArgs::class.java)
        try {
            val sourceUri = Uri.parse(args.sourcePath)
            val sourceFile = if (sourceUri.scheme == "file") {
                File(sourceUri.path ?: throw IllegalArgumentException("Invalid file URL"))
            } else if (sourceUri.scheme == null) {
                File(args.sourcePath)
            } else {
                null
            }

            val displayName = if (sourceUri.scheme == "content") {
                activity.contentResolver.query(
                    sourceUri,
                    arrayOf(OpenableColumns.DISPLAY_NAME),
                    null,
                    null,
                    null
                )?.use { cursor ->
                    if (cursor.moveToFirst()) {
                        cursor.getString(cursor.getColumnIndexOrThrow(OpenableColumns.DISPLAY_NAME))
                    } else {
                        null
                    }
                } ?: throw IllegalArgumentException("Unable to read selected media name")
            } else {
                sourceFile?.name ?: throw IllegalArgumentException("Unsupported media URI")
            }
            val extension = displayName.substringAfterLast('.', "")
                .takeIf { it.matches(Regex("[A-Za-z0-9]{1,10}")) }
                ?.let { ".$it" }
                .orEmpty()
            val outputDirectory = File(args.outputDirectory)
            if (!outputDirectory.exists() && !outputDirectory.mkdirs()) {
                throw IllegalStateException("Unable to create media storage directory")
            }
            val output = File(outputDirectory, "${args.fileKey}$extension")
            if (!output.isFile || output.length() == 0L) {
                val temporary = File(output.path + ".part")
                val input = if (sourceUri.scheme == "content") {
                    activity.contentResolver.openInputStream(sourceUri)
                        ?: throw IllegalArgumentException("Unable to open selected media")
                } else {
                    FileInputStream(sourceFile!!)
                }
                input.use { stream ->
                    temporary.outputStream().use { destination -> stream.copyTo(destination) }
                }
                if (!temporary.renameTo(output)) {
                    temporary.delete()
                    throw IllegalStateException("Unable to save selected media")
                }
            }
            invoke.resolveObject(mapOf("path" to output.absolutePath))
        } catch (error: Exception) {
            invoke.reject("Unable to import selected media: ${error.message}", error)
        }
    }

    @Command
    fun saveExport(invoke: Invoke) {
        val args = invoke.parseArgs(SaveExportArgs::class.java)
        val source = File(args.outputPath)
        if (!source.isFile || source.length() == 0L) {
            invoke.reject("Exported video was not found or is empty")
            return
        }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
            invoke.reject("Saving exported videos requires Android 10 or later")
            return
        }
        val name = args.displayName
            .replace(Regex("[^A-Za-z0-9._-]"), "_")
            .ifBlank { "MirCut-export.mp4" }
        val values = ContentValues().apply {
            put(MediaStore.Video.Media.DISPLAY_NAME, name)
            put(MediaStore.Video.Media.MIME_TYPE, "video/mp4")
            put(MediaStore.Video.Media.RELATIVE_PATH, "${Environment.DIRECTORY_MOVIES}/MirCut")
            put(MediaStore.Video.Media.IS_PENDING, 1)
        }
        val resolver = activity.contentResolver
        val uri = resolver.insert(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, values)
        if (uri == null) {
            invoke.reject("Unable to create a video in the Movies library")
            return
        }
        try {
            resolver.openOutputStream(uri, "w")?.use { output ->
                source.inputStream().use { input -> input.copyTo(output) }
            } ?: throw IllegalStateException("Unable to open the video library destination")
            values.clear()
            values.put(MediaStore.Video.Media.IS_PENDING, 0)
            if (resolver.update(uri, values, null, null) != 1) {
                throw IllegalStateException("Unable to publish the exported video")
            }
            invoke.resolveObject(mapOf("path" to name))
        } catch (error: Exception) {
            resolver.delete(uri, null, null)
            invoke.reject("Unable to save exported video: ${error.message}", error)
        }
    }

    @Command
    fun listTtsVoices(invoke: Invoke) {
        lateinit var tts: TextToSpeech
        tts = TextToSpeech(activity) { status ->
            if (status != TextToSpeech.SUCCESS) {
                invoke.reject("Android text-to-speech initialization failed")
                tts.shutdown()
                return@TextToSpeech
            }
            val voices = tts.voices.orEmpty()
                .filterNot { it.isNetworkConnectionRequired }
                .map {
                    mapOf(
                        "id" to it.name,
                        "name" to "${it.name} (${it.locale.displayName})"
                    )
                }
            invoke.resolveObject(mapOf("voices" to voices))
            tts.shutdown()
        }
    }

    @Command
    fun synthesizeSpeech(invoke: Invoke) {
        val args = invoke.parseArgs(SynthesizeSpeechArgs::class.java)
        if (args.text.isBlank()) {
            invoke.reject("Speech text cannot be empty")
            return
        }
        val output = File(args.outputPath)
        if (output.parentFile?.let { it.mkdirs() || it.isDirectory } != true) {
            invoke.reject("Unable to create speech output directory")
            return
        }
        output.delete()
        val utteranceId = "veditor-${System.nanoTime()}"
        val completed = AtomicBoolean(false)
        fun rejectOnce(message: String) {
            if (completed.compareAndSet(false, true)) {
                invoke.reject(message)
            }
        }
        lateinit var tts: TextToSpeech
        tts = TextToSpeech(activity) { status ->
            if (status != TextToSpeech.SUCCESS) {
                rejectOnce("Android text-to-speech initialization failed")
                tts.shutdown()
                return@TextToSpeech
            }
            if (args.voice != null) {
                val voice = tts.voices.orEmpty().firstOrNull { it.name == args.voice }
                if (voice == null || voice.isNetworkConnectionRequired) {
                    rejectOnce("Selected offline text-to-speech voice is unavailable")
                    tts.shutdown()
                    return@TextToSpeech
                }
                if (tts.setVoice(voice) != TextToSpeech.SUCCESS) {
                    rejectOnce("Unable to select Android text-to-speech voice")
                    tts.shutdown()
                    return@TextToSpeech
                }
            }
            tts.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
                override fun onStart(id: String?) = Unit

                override fun onDone(id: String?) {
                    if (output.isFile && output.length() > 0) {
                        if (completed.compareAndSet(false, true)) {
                            invoke.resolve(JSObject().put("path", output.absolutePath))
                        }
                    } else {
                        rejectOnce("Text-to-speech produced no audio")
                    }
                    tts.shutdown()
                }

                override fun onError(id: String?) {
                    rejectOnce("Android text-to-speech synthesis failed")
                    tts.shutdown()
                }
            })
            val result = tts.synthesizeToFile(args.text, Bundle(), output, utteranceId)
            if (result != TextToSpeech.SUCCESS) {
                rejectOnce("Unable to start Android text-to-speech synthesis")
                tts.shutdown()
            }
        }
    }
}

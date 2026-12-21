package com.veditor.mobilemedia

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.arthenica.ffmpegkit.FFmpegKit
import com.arthenica.ffmpegkit.FFprobeKit

@InvokeArg
class ExecuteArgs {
    var arguments: Array<String> = emptyArray()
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
}

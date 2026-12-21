import ffmpegkit
import SwiftRs
import Tauri

class ExecuteArgs: Decodable {
    var arguments: [String] = []
}
class VeditorMobileMediaPlugin: Plugin {
    @objc public func executeFfmpeg(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(ExecuteArgs.self)
        FFmpegKit.executeWithArgumentsAsync(args.arguments) { session in
            invoke.resolve([
                "returnCode": session?.getReturnCode()?.getValue() ?? -1,
                "output": session?.getOutput() ?? ""
            ])
        }
    }

    @objc public func executeFfprobe(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(ExecuteArgs.self)
        FFprobeKit.executeWithArgumentsAsync(args.arguments) { session in
            invoke.resolve([
                "returnCode": session?.getReturnCode()?.getValue() ?? -1,
                "output": session?.getOutput() ?? ""
            ])
        }
    }

    @objc public func cancel(_ invoke: Invoke) throws {
        FFmpegKit.cancel()
        invoke.resolve([:])
    }
}

@_cdecl("init_plugin_veditor_mobile_media")
func initPlugin() -> Plugin {
    VeditorMobileMediaPlugin()
}

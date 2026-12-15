// Pengukur memori: menjalankan patch kernelcache yang sama dengan `fw patch`, tanpa pohon restore.
import FirmwarePatcher
import Foundation
import VPhonePatchKit

setvbuf(stdout, nil, _IOLBF, 0)
let args = CommandLine.arguments
let presets = try VPhonePatchPreset.readAll(fromDirectory: URL(fileURLWithPath: args[2]))
let pipeline = FirmwarePipeline(
    vmDirectory: URL(fileURLWithPath: args[1]).deletingLastPathComponent(),
    variant: .jb, verbose: true, preset: presets.first { $0.isStandard }!)
let changed = try pipeline.patchKernelcacheFile(
    at: URL(fileURLWithPath: args[1]), iOSBase: VPhoneVersion("26.6.2"), cloudOS: VPhoneVersion("26.4"))
print("SELESAI changed=\(changed)")

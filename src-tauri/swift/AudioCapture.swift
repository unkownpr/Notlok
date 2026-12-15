import AVFoundation
import AppKit
import CoreMedia
import Foundation
import ScreenCaptureKit

/// Receives 16 kHz mono Float32 samples: pointer, count, and the context given at start.
public typealias SampleCallback = @convention(c) (UnsafePointer<Float>, Int32, UnsafeMutableRawPointer?) -> Void

/// System audio through ScreenCaptureKit. One capture at a time.
private final class AudioCapture: NSObject, SCStreamOutput, SCStreamDelegate {
    static let shared = AudioCapture()

    private let lock = NSLock()
    private var callback: SampleCallback?
    private var context: UnsafeMutableRawPointer?
    private var stream: SCStream?

    func start(_ callback: @escaping SampleCallback, _ context: UnsafeMutableRawPointer?) async throws {
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: false)
        guard let display = content.displays.first else {
            throw NSError(domain: "Notlok", code: 1)
        }

        // Audio only; the video frame is kept as small as the API allows.
        let configuration = SCStreamConfiguration()
        configuration.width = 2
        configuration.height = 2
        configuration.capturesAudio = true
        configuration.sampleRate = 16000
        configuration.channelCount = 1
        configuration.excludesCurrentProcessAudio = true

        let stream = SCStream(
            filter: SCContentFilter(display: display, excludingWindows: []),
            configuration: configuration,
            delegate: self)
        try stream.addStreamOutput(self, type: .audio, sampleHandlerQueue: DispatchQueue(label: "notlok.audio"))
        set(callback, context, stream)
        do {
            try await stream.startCapture()
        } catch {
            set(nil, nil, nil)
            throw error
        }
    }

    func stop() async {
        try? await current()?.stopCapture()
        // Taking the lock waits for a callback that is still running.
        set(nil, nil, nil)
    }

    private func current() -> SCStream? {
        lock.lock()
        defer { lock.unlock() }
        return stream
    }

    private func set(_ callback: SampleCallback?, _ context: UnsafeMutableRawPointer?, _ stream: SCStream?) {
        lock.lock()
        self.callback = callback
        self.context = context
        self.stream = stream
        lock.unlock()
    }

    func stream(_ stream: SCStream, didOutputSampleBuffer sampleBuffer: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .audio else { return }

        var blockBuffer: CMBlockBuffer?
        var list = AudioBufferList()
        let status = CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            sampleBuffer,
            bufferListSizeNeededOut: nil,
            bufferListOut: &list,
            bufferListSize: MemoryLayout<AudioBufferList>.size,
            blockBufferAllocator: nil,
            blockBufferMemoryAllocator: nil,
            flags: 0,
            blockBufferOut: &blockBuffer)
        guard status == noErr, let data = list.mBuffers.mData else { return }
        let count = Int32(Int(list.mBuffers.mDataByteSize) / MemoryLayout<Float>.size)

        lock.lock()
        defer { lock.unlock() }
        callback?(data.assumingMemoryBound(to: Float.self), count, context)
    }
}

/// Runs async work from a synchronous C entry point and waits for it.
private func wait(_ work: @escaping () async -> Bool) -> Bool {
    final class Outcome: @unchecked Sendable { var value = false }
    let outcome = Outcome()
    let done = DispatchSemaphore(value: 0)
    Task {
        outcome.value = await work()
        done.signal()
    }
    done.wait()
    return outcome.value
}

/// Starts system audio capture. Returns false when macOS refuses, usually because
/// Screen Recording permission is missing.
@_cdecl("sc_audio_capture_start")
public func sc_audio_capture_start(_ callback: @escaping SampleCallback, _ context: UnsafeMutableRawPointer?) -> Bool {
    wait {
        do {
            try await AudioCapture.shared.start(callback, context)
            return true
        } catch {
            return false
        }
    }
}

/// Stops capture. No callback runs after this returns.
@_cdecl("sc_audio_capture_stop")
public func sc_audio_capture_stop() {
    _ = wait {
        await AudioCapture.shared.stop()
        return true
    }
}

@_cdecl("sc_check_screen_recording_permission")
public func sc_check_screen_recording_permission() -> Bool {
    CGPreflightScreenCaptureAccess()
}

@_cdecl("sc_request_screen_recording_permission")
public func sc_request_screen_recording_permission() -> Bool {
    CGRequestScreenCaptureAccess()
}

/// 1 granted, 0 not asked yet, -1 denied.
@_cdecl("sc_check_microphone_permission")
public func sc_check_microphone_permission() -> Int32 {
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized: return 1
    case .notDetermined: return 0
    default: return -1
    }
}

/// Sets the Dock and About panel icon from PNG or ICNS bytes.
@_cdecl("sc_set_app_icon")
public func sc_set_app_icon(_ data: UnsafePointer<UInt8>, _ length: Int32) {
    if let image = NSImage(data: Data(bytes: data, count: Int(length))) {
        NSApplication.shared.applicationIconImage = image
    }
}

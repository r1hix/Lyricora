import Foundation
import LyricoraCoreBindings

/// Thread-safe bridge between the macOS Swift shell and the shared Rust `lyricora-core`.
///
/// The underlying `LyricoraCore` instance is initialized lazily (never from SwiftUI/`@Observable`
/// `init()` methods) and owns its own private Tokio runtime.
public final class CoreBridge: @unchecked Sendable {
    public static let shared = CoreBridge()

    private let lock = NSLock()
    private var _core: LyricoraCore?

    private init() {}

    public static func defaultCacheDirectory() -> String {
        let base = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first
        let dir = base?.appendingPathComponent("Lyricora", isDirectory: true)
        return dir?.path ?? ""
    }

    public func core() throws -> LyricoraCore {
        lock.lock()
        defer { lock.unlock() }
        if let existing = _core {
            return existing
        }
        let created = try LyricoraCore(cacheDir: Self.defaultCacheDirectory())
        _core = created
        return created
    }

    public func onPlaybackEvent(_ event: LyricoraCoreBindings.PlaybackEvent) {
        if let instance = try? core() {
            instance.onPlaybackEvent(event: event)
        }
    }

    public func playbackSnapshot() -> LyricoraCoreBindings.PlaybackSnapshot? {
        try? core().playbackSnapshot()
    }

    public func cancelActiveFetch() {
        try? core().cancelActiveFetch()
    }

    public func fetchLyrics(for track: Track, nowUnixSecs: UInt64 = UInt64(max(0, Date().timeIntervalSince1970))) async throws -> LyricsPayload {
        let instance = try core()
        let result = try await instance.fetchLyricsAsync(track: track.toCore(), nowUnixSecs: nowUnixSecs)
        return LyricsPayload.fromCore(result)
    }

    public static func secondsToNanoseconds(_ seconds: TimeInterval) -> UInt64 {
        guard seconds.isFinite, seconds > 0 else { return 0 }
        return UInt64(seconds * 1_000_000_000.0)
    }

    /// Produces a deterministic UUID from a core string ID so SwiftUI identity remains stable.
    static func stableUUID(from string: String) -> UUID {
        var h1: UInt64 = 0xcbf29ce484222325
        var h2: UInt64 = 0x84222325cbf29ce4
        let prime: UInt64 = 0x100000001b3
        for byte in string.utf8 {
            h1 ^= UInt64(byte)
            h1 = h1 &* prime
            h2 = h2 &* prime
            h2 ^= UInt64(byte)
        }
        var bytes = (
            UInt8((h1 >> 56) & 0xFF), UInt8((h1 >> 48) & 0xFF), UInt8((h1 >> 40) & 0xFF), UInt8((h1 >> 32) & 0xFF),
            UInt8((h1 >> 24) & 0xFF), UInt8((h1 >> 16) & 0xFF), UInt8((h1 >> 8) & 0xFF), UInt8(h1 & 0xFF),
            UInt8((h2 >> 56) & 0xFF), UInt8((h2 >> 48) & 0xFF), UInt8((h2 >> 40) & 0xFF), UInt8((h2 >> 32) & 0xFF),
            UInt8((h2 >> 24) & 0xFF), UInt8((h2 >> 16) & 0xFF), UInt8((h2 >> 8) & 0xFF), UInt8(h2 & 0xFF)
        )
        // Mark as deterministic RFC 4122 v5/variant-1 shape
        bytes.6 = (bytes.6 & 0x0F) | 0x50
        bytes.8 = (bytes.8 & 0x3F) | 0x80
        return UUID(uuid: bytes)
    }
}

// MARK: - Swift <-> UniFFI Model Conversions

extension PlaybackStatus {
    func toCore() -> LyricoraCoreBindings.PlaybackStatus {
        switch self {
        case .playing: return .playing
        case .paused: return .paused
        case .stopped: return .stopped
        case .unknown: return .unknown
        }
    }
}

extension Track {
    func toCore() -> LyricoraCoreBindings.Track {
        LyricoraCoreBindings.Track(
            id: id,
            title: title,
            artist: artist,
            album: album,
            duration: duration,
            artworkUrl: artworkURL?.absoluteString
        )
    }
}

extension LyricWord {
    func toCore() -> LyricoraCoreBindings.LyricWord {
        LyricoraCoreBindings.LyricWord(
            id: id.uuidString,
            text: text,
            startTime: startTime,
            endTime: endTime
        )
    }

    static func fromCore(_ core: LyricoraCoreBindings.LyricWord) -> LyricWord {
        LyricWord(
            id: CoreBridge.stableUUID(from: core.id),
            text: core.text,
            startTime: core.startTime,
            endTime: core.endTime
        )
    }
}

extension LyricLine {
    func toCore() -> LyricoraCoreBindings.LyricLine {
        LyricoraCoreBindings.LyricLine(
            id: id.uuidString,
            startTime: startTime,
            endTime: endTime,
            rawText: rawText,
            words: words.map { $0.toCore() }
        )
    }

    static func fromCore(_ core: LyricoraCoreBindings.LyricLine) -> LyricLine {
        LyricLine(
            id: CoreBridge.stableUUID(from: core.id),
            startTime: core.startTime,
            endTime: core.endTime,
            rawText: core.rawText,
            words: core.words.map(LyricWord.fromCore)
        )
    }
}

extension LyricsPayload {
    func toCore() -> LyricoraCoreBindings.LyricsPayload {
        LyricoraCoreBindings.LyricsPayload(
            lines: lines.map { $0.toCore() },
            isInstrumental: isInstrumental,
            isSynced: isSynced,
            plainLyrics: plainLyrics
        )
    }

    static func fromCore(_ core: LyricoraCoreBindings.LyricsPayload) -> LyricsPayload {
        LyricsPayload(
            lines: core.lines.map(LyricLine.fromCore),
            isInstrumental: core.isInstrumental,
            isSynced: core.isSynced,
            plainLyrics: core.plainLyrics
        )
    }
}

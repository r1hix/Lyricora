import Foundation
import LyricoraCoreBindings

public struct LyricWord: Identifiable, Equatable, Hashable, Sendable {
    public let id: UUID
    public let text: String
    public let startTime: TimeInterval
    public let endTime: TimeInterval

    public var isRTL: Bool {
        text.isRightToLeft
    }

    public init(id: UUID = UUID(), text: String, startTime: TimeInterval, endTime: TimeInterval) {
        self.id = id
        self.text = text
        self.startTime = startTime
        self.endTime = endTime
    }

    public func progress(at time: TimeInterval) -> Double {
        LyricoraCoreBindings.wordProgress(word: toCore(), timeSecs: time)
    }
}

public struct LyricLine: Identifiable, Equatable, Hashable, Sendable {
    public let id: UUID
    public let startTime: TimeInterval
    public var endTime: TimeInterval
    public let rawText: String
    public var words: [LyricWord]

    public init(
        id: UUID = UUID(),
        startTime: TimeInterval,
        endTime: TimeInterval,
        rawText: String,
        words: [LyricWord] = []
    ) {
        self.id = id
        self.startTime = startTime
        self.endTime = endTime
        self.rawText = rawText
        self.words = words
    }

    public var isRTL: Bool {
        rawText.isRightToLeft
    }

    public func isActive(at time: TimeInterval) -> Bool {
        LyricoraCoreBindings.lineIsActive(line: toCore(), timeSecs: time)
    }

    public func isPast(at time: TimeInterval) -> Bool {
        LyricoraCoreBindings.lineIsPast(line: toCore(), timeSecs: time)
    }

    public func isFuture(at time: TimeInterval) -> Bool {
        LyricoraCoreBindings.lineIsFuture(line: toCore(), timeSecs: time)
    }
}

public struct LyricsPayload: Equatable, Sendable {
    public let lines: [LyricLine]
    public let isInstrumental: Bool
    public let isSynced: Bool
    public let plainLyrics: String?

    public init(
        lines: [LyricLine] = [],
        isInstrumental: Bool = false,
        isSynced: Bool = false,
        plainLyrics: String? = nil
    ) {
        self.lines = lines
        self.isInstrumental = isInstrumental
        self.isSynced = isSynced
        self.plainLyrics = plainLyrics
    }

    public func activeLineIndex(for time: TimeInterval) -> Int? {
        LyricoraCoreBindings.activeLineIndex(payload: toCore(), timeSecs: time).map(Int.init)
    }

    /// Retrieves up to `before` non-empty lines preceding `activeIndex`,
    /// and up to `after` non-empty lines following `activeIndex`.
    /// Guarantees that instrumental/blank lines are skipped so no empty voids appear.
    public func surroundingLines(for activeIndex: Int?, before: Int = 2, after: Int = 3) -> (past: [LyricLine], next: [LyricLine]) {
        let activeU32 = activeIndex.flatMap { $0 >= 0 ? UInt32($0) : nil }
        let result = LyricoraCoreBindings.surroundingLines(
            payload: toCore(),
            activeIndex: activeU32,
            before: UInt32(max(0, before)),
            after: UInt32(max(0, after))
        )
        return (
            past: result.past.map(LyricLine.fromCore),
            next: result.next.map(LyricLine.fromCore)
        )
    }

    public var isRTL: Bool {
        LyricoraCoreBindings.payloadIsRtl(payload: toCore())
    }

    public static let empty = LyricsPayload(lines: [], isInstrumental: false, isSynced: false, plainLyrics: nil)
    public static let instrumental = LyricsPayload(
        lines: [
            LyricLine(startTime: 0, endTime: 9999, rawText: "♪ Instrumental ♪", words: [])
        ],
        isInstrumental: true,
        isSynced: true,
        plainLyrics: "♪ Instrumental ♪"
    )
}

// MARK: - Unicode Right-to-Left (RTL) Script Detection (delegated to lyricora-core)
extension String {
    public var isRightToLeft: Bool {
        LyricoraCoreBindings.isRightToLeft(text: self)
    }
}

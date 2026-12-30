import Foundation

@MainActor
public protocol PlaybackSource: AnyObject {
    var currentTrack: Track? { get }
    var playbackStatus: PlaybackStatus { get }
    var anchorPosition: TimeInterval { get }
    var anchorMediaTime: TimeInterval { get }
    var trackDuration: TimeInterval { get }
    var isPlaying: Bool { get }
    func interpolatedPosition(at mediaTime: TimeInterval) -> TimeInterval
}

@MainActor
public protocol LyricsProviding: AnyObject {
    var currentLyrics: LyricsPayload { get }
    var isLoading: Bool { get }
    var errorMessage: String? { get }
    func loadLyrics(for track: Track)
}

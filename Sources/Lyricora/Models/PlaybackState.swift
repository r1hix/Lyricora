import Foundation

public enum PlaybackStatus: String, Codable, Sendable {
    case playing = "Playing"
    case paused = "Paused"
    case stopped = "Stopped"
    case unknown = "Unknown"

    public var isPlaying: Bool {
        self == .playing
    }
}

public struct Track: Equatable, Hashable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let artist: String
    public let album: String
    public let duration: TimeInterval
    public var artworkURL: URL?

    public init(
        id: String,
        title: String,
        artist: String,
        album: String,
        duration: TimeInterval,
        artworkURL: URL? = nil
    ) {
        self.id = id
        self.title = title
        self.artist = artist
        self.album = album
        self.duration = duration
        self.artworkURL = artworkURL
    }

    public static let placeholder = Track(
        id: "placeholder",
        title: "Waiting for Spotify",
        artist: "Play a song in Spotify to begin",
        album: "Lyricora",
        duration: 210,
        artworkURL: nil
    )
}

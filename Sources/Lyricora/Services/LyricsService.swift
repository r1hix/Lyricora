import Foundation
import Observation
import LyricoraCoreBindings

@Observable
@MainActor
public final class LyricsService: LyricsProviding {
    public static let shared = LyricsService()

    public private(set) var currentLyrics: LyricsPayload = .empty
    public private(set) var isLoading: Bool = false
    public private(set) var errorMessage: String? = nil

    private var currentLoadingTrackId: String?

    public init() {}

    // MARK: - Public Fetch Method (delegated to lyricora-core)
    public func loadLyrics(for track: Track) {
        self.isLoading = true
        self.errorMessage = nil
        self.currentLoadingTrackId = track.id

        Task.detached(priority: .userInitiated) {
            do {
                let payload = try await CoreBridge.shared.fetchLyrics(for: track)
                let resolved: LyricsPayload
                if !payload.isInstrumental && !payload.isSynced && payload.lines.isEmpty && payload.plainLyrics == nil {
                    resolved = LyricsPayload(
                        lines: [],
                        isInstrumental: false,
                        isSynced: false,
                        plainLyrics: "No synchronized lyrics found for \"\(track.title)\"."
                    )
                } else {
                    resolved = payload
                }

                await MainActor.run { [weak self] in
                    guard let self = self, self.currentLoadingTrackId == track.id else { return }
                    self.currentLyrics = resolved
                    self.isLoading = false
                    self.errorMessage = nil
                }
            } catch CoreError.Cancelled {
                // Superseded by a newer track change; ignore cleanly.
            } catch {
                await MainActor.run { [weak self] in
                    guard let self = self, self.currentLoadingTrackId == track.id else { return }
                    self.currentLyrics = LyricsPayload(
                        lines: [],
                        isInstrumental: false,
                        isSynced: false,
                        plainLyrics: "No synchronized lyrics found for \"\(track.title)\"."
                    )
                    self.errorMessage = error.localizedDescription
                    self.isLoading = false
                }
            }
        }
    }

    // MARK: - Parsing Engine (delegated to lyricora-core)
    public nonisolated func parseLRCContent(_ lrc: String, trackDuration: TimeInterval) -> [LyricLine] {
        LyricoraCoreBindings.parseLrcContent(lrc: lrc, trackDuration: trackDuration).map(LyricLine.fromCore)
    }
}

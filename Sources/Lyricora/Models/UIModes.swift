import Foundation
import SwiftUI

public enum ViewMode: String, CaseIterable, Identifiable, Sendable {
    case miniHUD = "Mini HUD"
    case fullOverlay = "Full Lyrics"
    case ambientCanvas = "Ambient Canvas"

    public var id: String { rawValue }

    public var iconName: String {
        switch self {
        case .miniHUD:
            return "capsule"
        case .fullOverlay:
            return "quote.bubble.fill"
        case .ambientCanvas:
            return "sparkles.rectangle.stack.fill"
        }
    }

    public var windowSize: CGSize {
        switch self {
        case .miniHUD:
            return CGSize(width: 480, height: 72)
        case .fullOverlay:
            return CGSize(width: 460, height: 680)
        case .ambientCanvas:
            return CGSize(width: 900, height: 650)
        }
    }
}

#if os(macOS)
public enum TouchBarLyricsMode: String, CaseIterable, Identifiable, Sendable {
    case off = "Off"
    case lineByLine = "Line by Line"
    case wordFill = "Word Fill with Shaders"

    public var id: String { rawValue }

    public var iconName: String {
        switch self {
        case .off: return "slash.circle"
        case .lineByLine: return "text.alignleft"
        case .wordFill: return "sparkles"
        }
    }
}
#endif

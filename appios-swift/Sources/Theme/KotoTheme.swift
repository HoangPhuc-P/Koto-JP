import SwiftUI

extension Color {
    init(hex: UInt32, opacity: Double = 1.0) {
        let r = Double((hex >> 16) & 0xFF) / 255.0
        let g = Double((hex >> 8) & 0xFF) / 255.0
        let b = Double(hex & 0xFF) / 255.0
        self.init(.sRGB, red: r, green: g, blue: b, opacity: opacity)
    }
}

struct KotoBadgeColors {
    let container: Color
    let onContainer: Color
}

struct KotoRatingColors {
    let color: Color
    let container: Color
    let onContainer: Color
}

/// 1:1 WCAG 2.1 AA+/AAA Light & Dark palette matching `shared-design/tokens.json`.
struct KotoPalette {
    let background: Color
    let surface: Color
    let surfaceVariant: Color
    let surfaceElevated: Color
    let border: Color
    let borderStrong: Color
    let textPrimary: Color
    let textSecondary: Color
    let textMuted: Color

    let primary: Color
    let primaryButton: Color
    let primaryHover: Color
    let primaryContainer: Color
    let onPrimary: Color
    let onPrimaryContainer: Color

    let accent: Color
    let accentContainer: Color
    let onAccentContainer: Color

    let again: KotoRatingColors
    let hard: KotoRatingColors
    let good: KotoRatingColors
    let easy: KotoRatingColors

    let jlptN5: KotoBadgeColors
    let jlptN4: KotoBadgeColors
    let jlptN3: KotoBadgeColors
    let jlptN2: KotoBadgeColors
    let jlptN1: KotoBadgeColors

    let favorite: Color
    let heatmap: [Color]

    static let light = KotoPalette(
        background: Color(hex: 0xEEF2F7),
        surface: Color(hex: 0xFFFFFF),
        surfaceVariant: Color(hex: 0xE2E8F0),
        surfaceElevated: Color(hex: 0xFFFFFF),
        border: Color(hex: 0xCBD5E1),
        borderStrong: Color(hex: 0x64748B),
        textPrimary: Color(hex: 0x090E1A),
        textSecondary: Color(hex: 0x1E293B),
        textMuted: Color(hex: 0x3F4F66),
        primary: Color(hex: 0x4338CA),
        primaryButton: Color(hex: 0x4338CA),
        primaryHover: Color(hex: 0x3730A3),
        primaryContainer: Color(hex: 0xDCE4FF),
        onPrimary: Color(hex: 0xFFFFFF),
        onPrimaryContainer: Color(hex: 0x1E1B4B),
        accent: Color(hex: 0xBE123C),
        accentContainer: Color(hex: 0xFFE4E6),
        onAccentContainer: Color(hex: 0x881337),
        again: KotoRatingColors(color: Color(hex: 0xDC2626), container: Color(hex: 0xFEE2E2), onContainer: Color(hex: 0x991B1B)),
        hard: KotoRatingColors(color: Color(hex: 0xB45309), container: Color(hex: 0xFEF3C7), onContainer: Color(hex: 0x78350F)),
        good: KotoRatingColors(color: Color(hex: 0x047857), container: Color(hex: 0xD1FAE5), onContainer: Color(hex: 0x064E3B)),
        easy: KotoRatingColors(color: Color(hex: 0x4338CA), container: Color(hex: 0xDCE4FF), onContainer: Color(hex: 0x1E1B4B)),
        jlptN5: KotoBadgeColors(container: Color(hex: 0xDCFCE7), onContainer: Color(hex: 0x14532D)),
        jlptN4: KotoBadgeColors(container: Color(hex: 0xE0F2FE), onContainer: Color(hex: 0x0C4A6E)),
        jlptN3: KotoBadgeColors(container: Color(hex: 0xDCE4FF), onContainer: Color(hex: 0x1E1B4B)),
        jlptN2: KotoBadgeColors(container: Color(hex: 0xFEF3C7), onContainer: Color(hex: 0x78350F)),
        jlptN1: KotoBadgeColors(container: Color(hex: 0xFFE4E6), onContainer: Color(hex: 0x881337)),
        favorite: Color(hex: 0xB45309),
        heatmap: [
            Color(hex: 0xCBD5E1),
            Color(hex: 0xA5B4FC),
            Color(hex: 0x6366F1),
            Color(hex: 0x4338CA),
            Color(hex: 0x312E81)
        ]
    )

    static let dark = KotoPalette(
        background: Color(hex: 0x060A14),
        surface: Color(hex: 0x111827),
        surfaceVariant: Color(hex: 0x1B2538),
        surfaceElevated: Color(hex: 0x1E293B),
        border: Color(hex: 0x243044),
        borderStrong: Color(hex: 0x64748B),
        textPrimary: Color(hex: 0xFFFFFF),
        textSecondary: Color(hex: 0xE2E8F0),
        textMuted: Color(hex: 0xCBD5E1),
        primary: Color(hex: 0x818CF8),
        primaryButton: Color(hex: 0x4F46E5),
        primaryHover: Color(hex: 0x6366F1),
        primaryContainer: Color(hex: 0x2E2A72),
        onPrimary: Color(hex: 0xFFFFFF),
        onPrimaryContainer: Color(hex: 0xEEF2FF),
        accent: Color(hex: 0xFB7185),
        accentContainer: Color(hex: 0x6B122B),
        onAccentContainer: Color(hex: 0xFFE4E6),
        again: KotoRatingColors(color: Color(hex: 0xF87171), container: Color(hex: 0x5C1414), onContainer: Color(hex: 0xFECACA)),
        hard: KotoRatingColors(color: Color(hex: 0xFBBF24), container: Color(hex: 0x5C320A), onContainer: Color(hex: 0xFDE68A)),
        good: KotoRatingColors(color: Color(hex: 0x34D399), container: Color(hex: 0x064E3B), onContainer: Color(hex: 0xA7F3D0)),
        easy: KotoRatingColors(color: Color(hex: 0x818CF8), container: Color(hex: 0x2E2A72), onContainer: Color(hex: 0xE0E7FF)),
        jlptN5: KotoBadgeColors(container: Color(hex: 0x0D4A2E), onContainer: Color(hex: 0xBBF7D0)),
        jlptN4: KotoBadgeColors(container: Color(hex: 0x0A3E5E), onContainer: Color(hex: 0xBAE6FD)),
        jlptN3: KotoBadgeColors(container: Color(hex: 0x2E2A72), onContainer: Color(hex: 0xEEF2FF)),
        jlptN2: KotoBadgeColors(container: Color(hex: 0x5C320A), onContainer: Color(hex: 0xFDE68A)),
        jlptN1: KotoBadgeColors(container: Color(hex: 0x6B122B), onContainer: Color(hex: 0xFFE4E6)),
        favorite: Color(hex: 0xFBBF24),
        heatmap: [
            Color(hex: 0x1E293B),
            Color(hex: 0x312E81),
            Color(hex: 0x4F46E5),
            Color(hex: 0x818CF8),
            Color(hex: 0xC7D2FE)
        ]
    )

    static func forScheme(_ scheme: ColorScheme) -> KotoPalette {
        scheme == .dark ? .dark : .light
    }

    func jlptColors(for level: String) -> KotoBadgeColors {
        switch level.trimmingCharacters(in: .whitespacesAndNewlines).uppercased() {
        case "N5": return jlptN5
        case "N4": return jlptN4
        case "N3": return jlptN3
        case "N2": return jlptN2
        case "N1": return jlptN1
        default: return KotoBadgeColors(container: surfaceVariant, onContainer: textSecondary)
        }
    }

    func heatmapColor(count: Int32) -> Color {
        switch count {
        case ...0: return heatmap[0]
        case 1...4: return heatmap[1]
        case 5...14: return heatmap[2]
        case 15...29: return heatmap[3]
        default: return heatmap[4]
        }
    }
}

struct KotoCardModifier: ViewModifier {
    let palette: KotoPalette
    var cornerRadius: CGFloat = 16
    var padding: CGFloat = 16

    func body(content: Content) -> some View {
        content
            .padding(padding)
            .background(palette.surface, in: RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .stroke(palette.border, lineWidth: 1)
            )
    }
}

extension View {
    func kotoCard(_ palette: KotoPalette, cornerRadius: CGFloat = 16, padding: CGFloat = 16) -> some View {
        modifier(KotoCardModifier(palette: palette, cornerRadius: cornerRadius, padding: padding))
    }
}

import SwiftUI

/// Visual Japanese pitch accent contour rendered via SwiftUI `Canvas`.
struct PitchAccentView: View {
    let reading: String
    let pitchAccent: Int32

    @Environment(\.colorScheme) private var colorScheme

    static func splitMorae(_ kana: String) -> [String] {
        let smallKana: Set<Character> = [
            "ゃ", "ゅ", "ょ", "ぁ", "ぃ", "ぅ", "ぇ", "ぉ", "ゎ",
            "ャ", "ュ", "ョ", "ァ", "ィ", "ゥ", "ェ", "ォ", "ヮ"
        ]
        var result: [String] = []
        for ch in kana {
            if smallKana.contains(ch), !result.isEmpty {
                result[result.count - 1].append(ch)
            } else {
                result.append(String(ch))
            }
        }
        return result
    }

    /// Returns high (`true`) / low (`false`) pitch levels for each mora plus the trailing particle slot.
    static func pitchLevels(moraCount: Int, accent: Int) -> [Bool] {
        guard moraCount > 0 else { return [] }
        var levels = Array(repeating: false, count: moraCount + 1)
        if accent == 0 {
            // Heiban: L H H ... (particle H)
            levels[0] = false
            for i in 1...moraCount { levels[i] = true }
        } else if accent == 1 {
            // Atamadaka: H L L ... (particle L)
            levels[0] = true
        } else {
            // Nakadaka / Odaka: L H ... H (up to accent-1) then L ...
            levels[0] = false
            let highEnd = min(accent, moraCount)
            if highEnd >= 2 {
                for i in 1..<highEnd {
                    levels[i] = true
                }
            }
        }
        return levels
    }

    private func accentTypeLabel(moraCount: Int) -> String {
        let n = Int(pitchAccent)
        if n == 0 { return "Bằng [0] (Heiban)" }
        if n == 1 { return "Đầu cao [1] (Atamadaka)" }
        if n >= moraCount { return "Cuối cao [\(n)] (Odaka)" }
        return "Giữa cao [\(n)] (Nakadaka)"
    }

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        let morae = Self.splitMorae(reading)
        let accent = Int(pitchAccent)

        if morae.isEmpty || accent < 0 {
            EmptyView()
        } else {
            let levels = Self.pitchLevels(moraCount: morae.count, accent: accent)
            let slotWidth: CGFloat = 28
            let totalWidth = max(120, CGFloat(morae.count + 1) * slotWidth)

            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 8) {
                    Text("Trọng âm:")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(palette.textMuted)
                    Text(accentTypeLabel(moraCount: morae.count))
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(palette.onPrimaryContainer)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(palette.primaryContainer, in: Capsule())
                }

                ScrollView(.horizontal, showsIndicators: false) {
                    Canvas { context, size in
                        let highY: CGFloat = 14
                        let lowY: CGFloat = 34
                        let points: [CGPoint] = levels.enumerated().map { idx, isHigh in
                            CGPoint(
                                x: CGFloat(idx) * slotWidth + slotWidth / 2,
                                y: isHigh ? highY : lowY
                            )
                        }

                        // Contour segments
                        if points.count >= 2 {
                            for i in 0..<(points.count - 1) {
                                var seg = Path()
                                seg.move(to: points[i])
                                seg.addLine(to: points[i + 1])
                                let isParticleEdge = (i == morae.count - 1)
                                if isParticleEdge {
                                    context.stroke(
                                        seg,
                                        with: .color(palette.textMuted.opacity(0.65)),
                                        style: StrokeStyle(lineWidth: 2, dash: [4, 3])
                                    )
                                } else {
                                    context.stroke(
                                        seg,
                                        with: .color(palette.primary),
                                        style: StrokeStyle(lineWidth: 2.5, lineCap: .round)
                                    )
                                }
                            }
                        }

                        // Nodes & mora labels
                        for (idx, pt) in points.enumerated() {
                            let isParticle = (idx == morae.count)
                            let isDropPoint = (accent > 0 && idx == accent - 1)
                            let radius: CGFloat = isDropPoint ? 5.0 : 4.0
                            let dotRect = CGRect(
                                x: pt.x - radius,
                                y: pt.y - radius,
                                width: radius * 2,
                                height: radius * 2
                            )
                            if isParticle {
                                context.stroke(
                                    Path(ellipseIn: dotRect),
                                    with: .color(palette.textMuted),
                                    lineWidth: 1.8
                                )
                            } else {
                                context.fill(
                                    Path(ellipseIn: dotRect),
                                    with: .color(isDropPoint ? palette.accent : palette.primary)
                                )
                            }

                            let label = isParticle ? "が" : morae[idx]
                            let resolved = context.resolve(
                                Text(label)
                                    .font(.system(size: 13, weight: isParticle ? .regular : .semibold))
                                    .foregroundColor(isParticle ? palette.textMuted : palette.textPrimary)
                            )
                            context.draw(resolved, at: CGPoint(x: pt.x, y: 52), anchor: .center)
                        }
                    }
                    .frame(width: totalWidth, height: 64)
                }
            }
        }
    }
}

import SwiftUI

/// Wrapping flow layout using iOS 16 `Layout` protocol for Furigana segments and filter chips.
struct WrappingFlowLayout: Layout {
    var horizontalSpacing: CGFloat = 4
    var verticalSpacing: CGFloat = 6
    var alignment: HorizontalAlignment = .leading

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let maxWidth = proposal.width ?? .infinity
        let rows = computeRows(maxWidth: maxWidth, subviews: subviews)
        let totalHeight = rows.reduce(CGFloat(0)) { $0 + $1.height }
            + CGFloat(max(0, rows.count - 1)) * verticalSpacing
        let measuredWidth = rows.map(\.width).max() ?? 0
        return CGSize(
            width: maxWidth.isFinite ? min(maxWidth, measuredWidth) : measuredWidth,
            height: totalHeight
        )
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        let rows = computeRows(maxWidth: bounds.width, subviews: subviews)
        var y = bounds.minY
        for row in rows {
            let startX: CGFloat
            switch alignment {
            case .center:
                startX = bounds.minX + max(0, (bounds.width - row.width) / 2)
            case .trailing:
                startX = bounds.maxX - row.width
            default:
                startX = bounds.minX
            }
            var x = startX
            for item in row.items {
                let yOffset = y + (row.height - item.size.height)
                item.subview.place(
                    at: CGPoint(x: x, y: yOffset),
                    proposal: ProposedViewSize(item.size)
                )
                x += item.size.width + horizontalSpacing
            }
            y += row.height + verticalSpacing
        }
    }

    private struct RowItem {
        let subview: LayoutSubview
        let size: CGSize
    }

    private struct Row {
        var items: [RowItem] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    private func computeRows(maxWidth: CGFloat, subviews: Subviews) -> [Row] {
        var rows: [Row] = []
        var current = Row()

        for subview in subviews {
            let size = subview.sizeThatFits(.unspecified)
            let nextWidth = current.items.isEmpty ? size.width : current.width + horizontalSpacing + size.width
            if !current.items.isEmpty && nextWidth > maxWidth {
                rows.append(current)
                current = Row(items: [RowItem(subview: subview, size: size)], width: size.width, height: size.height)
            } else {
                current.items.append(RowItem(subview: subview, size: size))
                current.width = nextWidth
                current.height = max(current.height, size.height)
            }
        }
        if !current.items.isEmpty {
            rows.append(current)
        }
        return rows
    }
}

/// Renders Japanese Kanji/Kana text with aligned Furigana ruby annotations above kanji segments.
struct FuriganaTextView: View {
    let surface: String
    let reading: String
    var fontSize: CGFloat = 30
    var alignment: HorizontalAlignment = .center

    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        let segments = parseFurigana(surface: surface, reading: reading)
        let rubySize = max(10, fontSize * 0.38)

        WrappingFlowLayout(horizontalSpacing: 2, verticalSpacing: 4, alignment: alignment) {
            ForEach(Array(segments.enumerated()), id: \.offset) { _, seg in
                VStack(spacing: 1) {
                    Text(seg.ruby ?? " ")
                        .font(.system(size: rubySize, weight: .semibold))
                        .foregroundStyle(seg.ruby == nil ? Color.clear : palette.accent)
                        .lineLimit(1)
                        .fixedSize()
                    Text(seg.base)
                        .font(.system(size: fontSize, weight: .bold))
                        .foregroundStyle(palette.textPrimary)
                        .lineLimit(1)
                        .fixedSize()
                }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(reading.isEmpty ? surface : "\(surface), cách đọc \(reading)")
    }
}

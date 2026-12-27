import SwiftUI

struct ParsedKanjiStroke {
    let path: Path
    let startPoint: CGPoint
}

/// Pure-Swift SVG path parser for KanjiVG 109x109 stroke paths (`M/m`, `L/l`, `H/h`, `V/v`, `C/c`, `S/s`, `Q/q`, `T/t`, `Z/z`).
enum KanjiSvgParser {
    static func parseAll(_ strokePaths: String) -> [ParsedKanjiStroke] {
        strokePaths
            .components(separatedBy: .newlines)
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }
            .compactMap { parseStroke($0) }
    }

    static func parseStroke(_ d: String) -> ParsedKanjiStroke? {
        let tokens = tokenize(d)
        guard !tokens.isEmpty else { return nil }

        var path = Path()
        var current = CGPoint.zero
        var subpathStart = CGPoint.zero
        var firstMove: CGPoint?
        var lastCubicControl: CGPoint?
        var lastQuadControl: CGPoint?

        var idx = 0
        var activeCommand: Character?

        func nextNumber() -> CGFloat? {
            guard idx < tokens.count, case .number(let v) = tokens[idx] else { return nil }
            idx += 1
            return v
        }

        while idx < tokens.count {
            if case .command(let cmd) = tokens[idx] {
                activeCommand = cmd
                idx += 1
            } else if activeCommand == nil {
                break
            }

            guard let cmd = activeCommand else { break }
            let isRelative = cmd.isLowercase
            let upper = Character(cmd.uppercased())

            switch upper {
            case "M":
                guard let x = nextNumber(), let y = nextNumber() else { return nil }
                let target = isRelative ? CGPoint(x: current.x + x, y: current.y + y) : CGPoint(x: x, y: y)
                path.move(to: target)
                current = target
                subpathStart = target
                if firstMove == nil { firstMove = target }
                lastCubicControl = nil
                lastQuadControl = nil
                // Subsequent coordinate pairs after M/m are treated as implicit L/l.
                activeCommand = isRelative ? "l" : "L"

            case "L":
                guard let x = nextNumber(), let y = nextNumber() else { break }
                let target = isRelative ? CGPoint(x: current.x + x, y: current.y + y) : CGPoint(x: x, y: y)
                path.addLine(to: target)
                current = target
                lastCubicControl = nil
                lastQuadControl = nil

            case "H":
                guard let x = nextNumber() else { break }
                let target = CGPoint(x: isRelative ? current.x + x : x, y: current.y)
                path.addLine(to: target)
                current = target
                lastCubicControl = nil
                lastQuadControl = nil

            case "V":
                guard let y = nextNumber() else { break }
                let target = CGPoint(x: current.x, y: isRelative ? current.y + y : y)
                path.addLine(to: target)
                current = target
                lastCubicControl = nil
                lastQuadControl = nil

            case "C":
                guard let x1 = nextNumber(), let y1 = nextNumber(),
                      let x2 = nextNumber(), let y2 = nextNumber(),
                      let x = nextNumber(), let y = nextNumber() else { break }
                let c1 = isRelative ? CGPoint(x: current.x + x1, y: current.y + y1) : CGPoint(x: x1, y: y1)
                let c2 = isRelative ? CGPoint(x: current.x + x2, y: current.y + y2) : CGPoint(x: x2, y: y2)
                let end = isRelative ? CGPoint(x: current.x + x, y: current.y + y) : CGPoint(x: x, y: y)
                path.addCurve(to: end, control1: c1, control2: c2)
                current = end
                lastCubicControl = c2
                lastQuadControl = nil

            case "S":
                guard let x2 = nextNumber(), let y2 = nextNumber(),
                      let x = nextNumber(), let y = nextNumber() else { break }
                let c1: CGPoint
                if let prev = lastCubicControl {
                    c1 = CGPoint(x: 2 * current.x - prev.x, y: 2 * current.y - prev.y)
                } else {
                    c1 = current
                }
                let c2 = isRelative ? CGPoint(x: current.x + x2, y: current.y + y2) : CGPoint(x: x2, y: y2)
                let end = isRelative ? CGPoint(x: current.x + x, y: current.y + y) : CGPoint(x: x, y: y)
                path.addCurve(to: end, control1: c1, control2: c2)
                current = end
                lastCubicControl = c2
                lastQuadControl = nil

            case "Q":
                guard let x1 = nextNumber(), let y1 = nextNumber(),
                      let x = nextNumber(), let y = nextNumber() else { break }
                let ctrl = isRelative ? CGPoint(x: current.x + x1, y: current.y + y1) : CGPoint(x: x1, y: y1)
                let end = isRelative ? CGPoint(x: current.x + x, y: current.y + y) : CGPoint(x: x, y: y)
                path.addQuadCurve(to: end, control: ctrl)
                current = end
                lastQuadControl = ctrl
                lastCubicControl = nil

            case "T":
                guard let x = nextNumber(), let y = nextNumber() else { break }
                let ctrl: CGPoint
                if let prev = lastQuadControl {
                    ctrl = CGPoint(x: 2 * current.x - prev.x, y: 2 * current.y - prev.y)
                } else {
                    ctrl = current
                }
                let end = isRelative ? CGPoint(x: current.x + x, y: current.y + y) : CGPoint(x: x, y: y)
                path.addQuadCurve(to: end, control: ctrl)
                current = end
                lastQuadControl = ctrl
                lastCubicControl = nil

            case "Z":
                path.closeSubpath()
                current = subpathStart
                lastCubicControl = nil
                lastQuadControl = nil
                activeCommand = nil

            default:
                return nil
            }
        }

        guard let start = firstMove else { return nil }
        return ParsedKanjiStroke(path: path, startPoint: start)
    }

    private enum Token {
        case command(Character)
        case number(CGFloat)
    }

    private static func tokenize(_ d: String) -> [Token] {
        let chars = Array(d)
        let n = chars.count
        var i = 0
        var out: [Token] = []

        while i < n {
            let ch = chars[i]
            if ch == " " || ch == "\t" || ch == "\n" || ch == "\r" || ch == "," {
                i += 1
                continue
            }
            if ch.isLetter && ch != "e" && ch != "E" {
                out.append(.command(ch))
                i += 1
                continue
            }
            if ch == "+" || ch == "-" || ch == "." || ch.isNumber {
                let start = i
                if chars[i] == "+" || chars[i] == "-" { i += 1 }
                var seenDot = false
                while i < n {
                    if chars[i].isNumber {
                        i += 1
                    } else if chars[i] == "." && !seenDot {
                        seenDot = true
                        i += 1
                    } else {
                        break
                    }
                }
                if i < n && (chars[i] == "e" || chars[i] == "E") {
                    i += 1
                    if i < n && (chars[i] == "+" || chars[i] == "-") { i += 1 }
                    while i < n && chars[i].isNumber { i += 1 }
                }
                let slice = String(chars[start..<i])
                if let val = Double(slice) {
                    out.append(.number(CGFloat(val)))
                }
                continue
            }
            i += 1
        }
        return out
    }
}

/// Interactive KanjiVG stroke-order diagram with animated playback & step controls.
struct KanjiStrokeView: View {
    let strokePaths: String
    var diagramSize: CGFloat = 152

    @State private var visibleCount: Int = 0
    @State private var isStepping: Bool = false
    @State private var isPlaying: Bool = false
    @Environment(\.colorScheme) private var colorScheme

    private var strokes: [ParsedKanjiStroke] {
        KanjiSvgParser.parseAll(strokePaths)
    }

    var body: some View {
        let parsed = strokes
        let total = parsed.count
        let palette = KotoPalette.forScheme(colorScheme)

        if total == 0 {
            EmptyView()
        } else {
            let effectiveVisible = visibleCount == 0 ? total : min(visibleCount, total)
            let pad: CGFloat = 10
            let inner = max(24, diagramSize - pad * 2)
            let scale = inner / 109.0

            HStack(alignment: .center, spacing: 14) {
                ZStack(alignment: .topLeading) {
                    Canvas { context, size in
                        let guideColor = palette.border
                        let dashStyle = StrokeStyle(lineWidth: 1, dash: [5, 5])

                        var vLine = Path()
                        vLine.move(to: CGPoint(x: size.width / 2, y: 6))
                        vLine.addLine(to: CGPoint(x: size.width / 2, y: size.height - 6))
                        context.stroke(vLine, with: .color(guideColor), style: dashStyle)

                        var hLine = Path()
                        hLine.move(to: CGPoint(x: 6, y: size.height / 2))
                        hLine.addLine(to: CGPoint(x: size.width - 6, y: size.height / 2))
                        context.stroke(hLine, with: .color(guideColor), style: dashStyle)

                        let transform = CGAffineTransform(translationX: pad, y: pad)
                            .scaledBy(x: scale, y: scale)

                        // Faint guide strokes for upcoming strokes
                        for i in effectiveVisible..<total {
                            let scaledPath = parsed[i].path.applying(transform)
                            context.stroke(
                                scaledPath,
                                with: .color(guideColor.opacity(0.65)),
                                style: StrokeStyle(lineWidth: 3.2, lineCap: .round, lineJoin: .round)
                            )
                        }

                        // Drawn strokes
                        for i in 0..<effectiveVisible {
                            let isActive = isStepping && i == effectiveVisible - 1
                            let scaledPath = parsed[i].path.applying(transform)
                            context.stroke(
                                scaledPath,
                                with: .color(isActive ? palette.accent : palette.textPrimary),
                                style: StrokeStyle(
                                    lineWidth: isActive ? 5.2 : 4.0,
                                    lineCap: .round,
                                    lineJoin: .round
                                )
                            )
                        }
                    }

                    // Stroke start number markers
                    ForEach(0..<effectiveVisible, id: \.self) { i in
                        let isActive = isStepping && i == effectiveVisible - 1
                        let sx = min(max(pad + parsed[i].startPoint.x * scale - 7, 1), diagramSize - 16)
                        let sy = min(max(pad + parsed[i].startPoint.y * scale - 7, 1), diagramSize - 16)

                        Text("\(i + 1)")
                            .font(.system(size: 8.5, weight: .bold))
                            .foregroundStyle(isActive ? palette.onPrimary : palette.onPrimaryContainer)
                            .frame(width: 15, height: 15)
                            .background(
                                isActive ? palette.accent : palette.primaryContainer,
                                in: Circle()
                            )
                            .offset(x: sx, y: sy)
                    }
                }
                .frame(width: diagramSize, height: diagramSize)
                .background(palette.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                .overlay(
                    RoundedRectangle(cornerRadius: 12, style: .continuous)
                        .stroke(palette.border, lineWidth: 1)
                )

                VStack(alignment: .leading, spacing: 8) {
                    Text("Nét \(effectiveVisible) / \(total)")
                        .font(.subheadline.weight(.bold))
                        .foregroundStyle(palette.textPrimary)

                    HStack(spacing: 6) {
                        Button("Trước") {
                            isPlaying = false
                            isStepping = true
                            visibleCount = max(1, effectiveVisible - 1)
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)

                        Button(isPlaying ? "Dừng" : "Phát") {
                            if isPlaying {
                                isPlaying = false
                            } else {
                                isStepping = true
                                if effectiveVisible >= total {
                                    visibleCount = 1
                                }
                                isPlaying = true
                            }
                        }
                        .buttonStyle(.borderedProminent)
                        .controlSize(.small)
                    }

                    HStack(spacing: 6) {
                        Button("Tiếp") {
                            isPlaying = false
                            isStepping = true
                            visibleCount = effectiveVisible >= total ? 1 : effectiveVisible + 1
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)

                        Button("Tất cả") {
                            isPlaying = false
                            isStepping = false
                            visibleCount = total
                        }
                        .buttonStyle(.borderless)
                        .controlSize(.small)
                    }
                }
            }
            .onAppear {
                visibleCount = total
                isStepping = false
                isPlaying = false
            }
            .onChange(of: strokePaths) { _ in
                visibleCount = strokes.count
                isStepping = false
                isPlaying = false
            }
            .task(id: isPlaying) {
                guard isPlaying else { return }
                while isPlaying && !Task.isCancelled {
                    try? await Task.sleep(nanoseconds: 650_000_000)
                    guard isPlaying && !Task.isCancelled else { break }
                    if visibleCount >= total {
                        isPlaying = false
                    } else {
                        visibleCount += 1
                    }
                }
            }
        }
    }
}

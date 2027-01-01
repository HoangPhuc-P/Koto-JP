import SwiftUI

struct CoursesView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 0) {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        ForEach(CourseSegment.allCases) { seg in
                            let selected = vm.courseSegment == seg
                            Button {
                                vm.courseSegment = seg
                            } label: {
                                Text(seg.title)
                                    .font(.caption.weight(.bold))
                                    .foregroundStyle(selected ? palette.onPrimary : palette.textSecondary)
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 8)
                                    .background(
                                        selected ? palette.primaryButton : palette.surfaceVariant,
                                        in: Capsule()
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal, 16)
                    .padding(.vertical, 10)
                }
                .background(palette.surface)

                Divider()

                switch vm.courseSegment {
                case .vocab:
                    VocabCourseView()
                case .kanji:
                    KanjiCourseView()
                case .grammar:
                    GrammarCourseView()
                case .reading:
                    ReadingCourseView()
                case .kana:
                    KanaCourseView()
                }
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Khóa học")
        }
    }
}

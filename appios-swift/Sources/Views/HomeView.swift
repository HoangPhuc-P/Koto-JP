import SwiftUI

struct HomeView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var onboardingLevel: TargetJlptOption = .n5
    @State private var onboardingGoal: Int = 20

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            ScrollView {
                VStack(spacing: 16) {
                    if !vm.settings.onboardingDone {
                        onboardingCard(palette: palette)
                    } else {
                        heroBanner(palette: palette)
                    }

                    kpiRow(palette: palette)

                    if vm.stats.leechCount > 0 {
                        leechNudgeCard(palette: palette)
                    }

                    suggestedLessonsSection(palette: palette)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Hôm nay")
            .toolbar {
                ToolbarItem(placement: .navigationBarTrailing) {
                    Button {
                        vm.quickLookupQuery = ""
                        vm.quickLookupSheetPresented = true
                    } label: {
                        Image(systemName: "magnifyingglass.circle.fill")
                            .font(.title3)
                            .foregroundStyle(palette.primary)
                    }
                    .accessibilityLabel("Tra cứu nhanh")
                }
            }
            .refreshable {
                await vm.refreshAllData()
            }
        }
    }

    // MARK: - Day-0 Onboarding Card

    @ViewBuilder
    private func onboardingCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 10) {
                Image(systemName: "sparkles")
                    .font(.title2)
                    .foregroundStyle(palette.primary)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Chào mừng đến với KotoJP")
                        .font(.headline.bold())
                        .foregroundStyle(palette.textPrimary)
                    Text("Chọn trình độ mục tiêu và nhịp học hằng ngày của bạn")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
            }

            VStack(alignment: .leading, spacing: 8) {
                Text("Trình độ của bạn")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(palette.textSecondary)

                WrappingFlowLayout(horizontalSpacing: 8, verticalSpacing: 8) {
                    ForEach(TargetJlptOption.allCases) { opt in
                        let selected = onboardingLevel == opt
                        Button {
                            onboardingLevel = opt
                        } label: {
                            Text(opt.shortLabel)
                                .font(.footnote.weight(.semibold))
                                .foregroundStyle(selected ? palette.onPrimary : palette.textPrimary)
                                .padding(.horizontal, 12)
                                .padding(.vertical, 8)
                                .background(
                                    selected ? palette.primaryButton : palette.surfaceVariant,
                                    in: Capsule()
                                )
                        }
                        .buttonStyle(.plain)
                    }
                }

                Text(onboardingLevel.descriptionVi)
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)
            }

            VStack(alignment: .leading, spacing: 8) {
                Text("Mục tiêu mỗi ngày")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(palette.textSecondary)

                HStack(spacing: 10) {
                    ForEach([10, 20, 30], id: \.self) { goal in
                        let selected = onboardingGoal == goal
                        Button {
                            onboardingGoal = goal
                        } label: {
                            VStack(spacing: 2) {
                                Text("\(goal)")
                                    .font(.headline.bold())
                                Text("thẻ/ngày")
                                    .font(.caption2)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 10)
                            .foregroundStyle(selected ? palette.onPrimary : palette.textPrimary)
                            .background(
                                selected ? palette.primaryButton : palette.surfaceVariant,
                                in: RoundedRectangle(cornerRadius: 12, style: .continuous)
                            )
                        }
                        .buttonStyle(.plain)
                    }
                }
            }

            Button {
                Task {
                    await vm.completeOnboarding(level: onboardingLevel, dailyGoal: onboardingGoal)
                }
            } label: {
                Text("Bắt đầu hành trình")
                    .font(.headline)
                    .foregroundStyle(palette.onPrimary)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 13)
                    .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
            }
            .buttonStyle(.plain)
        }
        .kotoCard(palette)
    }

    // MARK: - Accurate Hero Banner (No Day-0 False Completion)

    @ViewBuilder
    private func heroBanner(palette: KotoPalette) -> some View {
        let reviewed = Int(vm.stats.reviewedToday)
        let due = Int(vm.stats.dueCount)
        let goal = max(1, vm.settings.dailyGoal)
        let progress = min(1.0, Double(reviewed) / Double(goal))
        let isBeginner = vm.settings.targetJlptLevel.uppercased() == "BEGINNER"

        let headline: String
        let subtitle: String
        let ctaLabel: String

        if reviewed == 0 && due == 0 {
            headline = "Bắt đầu phiên học hôm nay!"
            subtitle = isBeginner
                ? "Làm quen bảng chữ cái Hiragana/Katakana hoặc học những từ N5 đầu tiên."
                : "Chưa có thẻ quá hạn — hãy học \(goal) từ mới theo lộ trình \(vm.settings.targetJlptLevel)."
            ctaLabel = isBeginner ? "Học Bảng chữ cái" : "Học từ mới ngay"
        } else if due > 0 {
            headline = "Còn \(due) thẻ cần ôn hôm nay"
            subtitle = "Đã hoàn thành \(reviewed)/\(goal) thẻ mục tiêu hôm nay."
            ctaLabel = "Ôn tập ngay"
        } else if reviewed >= goal {
            headline = "Xuất sắc! Hoàn thành mục tiêu hôm nay"
            subtitle = "Bạn đã ôn \(reviewed)/\(goal) thẻ và không còn thẻ nào quá hạn."
            ctaLabel = "Học thêm từ mới"
        } else {
            headline = "Đã ôn hết thẻ đến hạn"
            subtitle = "Tiến độ hôm nay: \(reviewed)/\(goal) thẻ. Học thêm từ mới để đạt mục tiêu nhé!"
            ctaLabel = "Học thêm từ mới"
        }

        VStack(alignment: .leading, spacing: 14) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 6) {
                        JlptBadge(level: vm.settings.targetJlptLevel)
                        Text("Mục tiêu \(goal) thẻ/ngày")
                            .font(.caption.weight(.medium))
                            .foregroundStyle(palette.onPrimaryContainer.opacity(0.85))
                    }
                    Text(headline)
                        .font(.title3.bold())
                        .foregroundStyle(palette.onPrimaryContainer)
                    Text(subtitle)
                        .font(.footnote)
                        .foregroundStyle(palette.onPrimaryContainer.opacity(0.85))
                }
                Spacer(minLength: 8)
            }

            VStack(alignment: .leading, spacing: 4) {
                ProgressView(value: progress)
                    .tint(palette.primary)
                HStack {
                    Text("\(reviewed) / \(goal) thẻ hôm nay")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(palette.onPrimaryContainer)
                    Spacer()
                    Text("\(Int(progress * 100))%")
                        .font(.caption2.weight(.bold))
                        .foregroundStyle(palette.onPrimaryContainer)
                }
            }

            Button {
                if reviewed == 0 && due == 0 && isBeginner {
                    vm.openKanaChart()
                } else {
                    Task { await vm.startTargetDailyReview() }
                }
            } label: {
                HStack {
                    Image(systemName: "play.fill")
                    Text(ctaLabel)
                        .fontWeight(.semibold)
                }
                .foregroundStyle(palette.onPrimary)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 12)
                .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            }
            .buttonStyle(.plain)
        }
        .padding(18)
        .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
    }

    // MARK: - 3 KPI Cards

    @ViewBuilder
    private func kpiRow(palette: KotoPalette) -> some View {
        let retentionPct = vm.stats.retentionRate > 0 ? "\(Int((vm.stats.retentionRate * 100).rounded()))%" : "—"

        HStack(spacing: 10) {
            kpiCard(
                icon: "flame.fill",
                iconColor: palette.favorite,
                value: "\(vm.stats.streakDays)",
                label: "Chuỗi ngày",
                palette: palette
            )
            kpiCard(
                icon: "checkmark.seal.fill",
                iconColor: palette.good.color,
                value: "\(vm.stats.masteredCount)",
                label: "Đã thuộc",
                palette: palette
            )
            kpiCard(
                icon: "brain.head.profile",
                iconColor: palette.primary,
                value: retentionPct,
                label: "Độ nhớ",
                palette: palette
            )
        }
    }

    @ViewBuilder
    private func kpiCard(icon: String, iconColor: Color, value: String, label: String, palette: KotoPalette) -> some View {
        VStack(spacing: 6) {
            Image(systemName: icon)
                .font(.title3)
                .foregroundStyle(iconColor)
            Text(value)
                .font(.title3.bold())
                .foregroundStyle(palette.textPrimary)
                .lineLimit(1)
                .minimumScaleFactor(0.8)
            Text(label)
                .font(.caption)
                .foregroundStyle(palette.textMuted)
        }
        .frame(maxWidth: .infinity)
        .kotoCard(palette, cornerRadius: 14, padding: 12)
    }

    // MARK: - Leech Nudge Card

    @ViewBuilder
    private func leechNudgeCard(palette: KotoPalette) -> some View {
        Button {
            vm.selectedTab = .stats
        } label: {
            HStack(spacing: 12) {
                Image(systemName: "exclamationmark.bubble.fill")
                    .font(.title3)
                    .foregroundStyle(palette.accent)
                    .padding(10)
                    .background(palette.accentContainer, in: Circle())

                VStack(alignment: .leading, spacing: 2) {
                    Text("\(vm.stats.leechCount) từ hay quên cần củng cố")
                        .font(.subheadline.weight(.bold))
                        .foregroundStyle(palette.textPrimary)
                    Text("Xem danh sách các từ bạn thường nhầm để ghi nhớ chắc hơn")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
                Spacer()
                Image(systemName: "chevron.right")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(palette.textMuted)
            }
            .kotoCard(palette, cornerRadius: 14, padding: 14)
        }
        .buttonStyle(.plain)
    }

    // MARK: - 3 Target-JLPT Suggested Lessons

    @ViewBuilder
    private func suggestedLessonsSection(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Bài học gợi ý cho bạn")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Button("Xem tất cả") {
                    vm.courseSegment = .vocab
                    vm.selectedTab = .courses
                }
                .font(.footnote.weight(.semibold))
                .foregroundStyle(palette.primary)
            }

            if vm.suggestedLessons.isEmpty {
                Text("Chưa có bài học gợi ý.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .kotoCard(palette)
            } else {
                ForEach(vm.suggestedLessons) { lesson in
                    let pct = lesson.total > 0 ? Double(lesson.mastered) / Double(lesson.total) : 0
                    Button {
                        Task { await vm.startPracticeForLesson(lesson.lesson, mode: .flashcard) }
                    } label: {
                        VStack(alignment: .leading, spacing: 8) {
                            HStack {
                                JlptBadge(level: lesson.level)
                                Text("Bài \(lesson.lesson)")
                                    .font(.caption.weight(.bold))
                                    .foregroundStyle(palette.textMuted)
                                Spacer()
                                if lesson.due > 0 {
                                    Text("\(lesson.due) cần ôn")
                                        .font(.caption2.weight(.bold))
                                        .foregroundStyle(palette.onAccentContainer)
                                        .padding(.horizontal, 8)
                                        .padding(.vertical, 3)
                                        .background(palette.accentContainer, in: Capsule())
                                }
                            }
                            Text(lesson.title)
                                .font(.subheadline.weight(.bold))
                                .foregroundStyle(palette.textPrimary)
                                .multilineTextAlignment(.leading)

                            ProgressView(value: pct)
                                .tint(palette.primary)

                            HStack {
                                Text("\(lesson.mastered)/\(lesson.total) từ đã thuộc")
                                    .font(.caption)
                                    .foregroundStyle(palette.textMuted)
                                Spacer()
                                Text("Học ngay →")
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(palette.primary)
                            }
                        }
                        .kotoCard(palette, cornerRadius: 14, padding: 14)
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }
}

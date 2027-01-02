import SwiftUI

struct HomeView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var onboardingLevel: TargetJlptOption = .n5
    @State private var onboardingGoal: Int = 20
    @State private var showPlacementTest = false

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

                    targetLevelProgressCard(palette: palette)

                    dailyChecklistCard(palette: palette)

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
            .sheet(isPresented: $showPlacementTest) {
                PlacementTestSheetView()
                    .environmentObject(vm)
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

            Button {
                showPlacementTest = true
            } label: {
                Label("Placement Test 2 phút (Gợi ý trình độ)", systemImage: "checklist")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(palette.primary)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 10)
                    .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            }
            .buttonStyle(.plain)
        }
        .kotoCard(palette)
    }

    // MARK: - Accurate Hero Banner (No Day-0 False Completion)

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

        return VStack(alignment: .leading, spacing: 14) {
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

            HStack(spacing: 10) {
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

                Button {
                    showPlacementTest = true
                } label: {
                    Image(systemName: "slider.horizontal.below.rectangle")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimaryContainer)
                        .frame(width: 46, height: 44)
                        .background(palette.surface.opacity(0.75), in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Kiểm tra đầu vào 2 phút")
            }
        }
        .padding(18)
        .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
    }

    // MARK: - Target Level Quick Switcher & Progress Card

    @ViewBuilder
    private func targetLevelProgressCard(palette: KotoPalette) -> some View {
        let levelOptions: [TargetJlptOption] = [.n5, .n4, .n3, .n2, .n1]
        let currentRaw = vm.settings.targetJlptLevel.uppercased()
        let activeLevelLabel = vm.activeLevelProgress?.level.uppercased() ?? (vm.activeTargetLevelOption.coreLevelFilter.isEmpty ? "N5" : vm.activeTargetLevelOption.coreLevelFilter)

        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Mục tiêu JLPT \(activeLevelLabel)")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                if let p = vm.activeLevelProgress, p.bestMockScore > 0 {
                    Text("Thi thử tốt nhất: \(p.bestMockScore)/100")
                        .font(.caption2.weight(.bold))
                        .foregroundStyle(palette.good.color)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(palette.good.container, in: Capsule())
                }
            }

            HStack(spacing: 6) {
                ForEach(levelOptions) { opt in
                    let isSelected = currentRaw == opt.rawValue || (currentRaw == "BEGINNER" && opt == .n5)
                    Button {
                        Task { await vm.switchTargetLevel(opt) }
                    } label: {
                        Text(opt.shortLabel)
                            .font(.caption.weight(.bold))
                            .foregroundStyle(isSelected ? palette.onPrimary : palette.textSecondary)
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 7)
                            .background(
                                isSelected ? palette.primaryButton : palette.surfaceVariant,
                                in: RoundedRectangle(cornerRadius: 10, style: .continuous)
                            )
                    }
                    .buttonStyle(.plain)
                }
            }

            if let p = vm.activeLevelProgress {
                let vocabPct = p.vocabTotal > 0 ? min(1.0, Double(p.vocabMastered) / Double(p.vocabTotal)) : 0
                VStack(spacing: 8) {
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            Text("\(p.vocabMastered) / \(p.vocabTotal) từ \(p.level)")
                                .font(.subheadline.weight(.bold))
                                .foregroundStyle(palette.textPrimary)
                            Spacer()
                            Text("\(Int(vocabPct * 100))%")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(palette.primary)
                        }
                        ProgressView(value: vocabPct)
                            .tint(palette.primary)
                    }

                    HStack(spacing: 8) {
                        levelMiniMetric(
                            title: "Kanji",
                            value: "\(p.kanjiMastered)/\(p.kanjiTotal)",
                            due: Int(p.kanjiDue),
                            palette: palette
                        ) {
                            Task { await vm.openKanjiCourse(level: p.level) }
                        }
                        levelMiniMetric(
                            title: "Ngữ pháp",
                            value: "\(p.grammarMastered)/\(p.grammarTotal)",
                            due: Int(p.grammarDue),
                            palette: palette
                        ) {
                            vm.grammarLevelFilter = p.level
                            vm.courseSegment = .grammar
                            vm.selectedTab = .courses
                            Task { await vm.searchGrammarNow() }
                        }
                        levelMiniMetric(
                            title: "Đọc hiểu",
                            value: "\(p.readingCompleted)/\(p.readingTotal)",
                            due: 0,
                            palette: palette
                        ) {
                            vm.readingLevelFilter = p.level
                            vm.courseSegment = .reading
                            vm.selectedTab = .courses
                            Task { await vm.loadReadingPassages() }
                        }
                    }
                }
            }
        }
        .kotoCard(palette, cornerRadius: 16, padding: 14)
    }

    @ViewBuilder
    private func levelMiniMetric(
        title: String,
        value: String,
        due: Int,
        palette: KotoPalette,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.caption2)
                    .foregroundStyle(palette.textMuted)
                Text(value)
                    .font(.caption.bold())
                    .foregroundStyle(palette.textPrimary)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
                if due > 0 {
                    Text("\(due) đến hạn")
                        .font(.system(size: 9.5, weight: .bold))
                        .foregroundStyle(palette.accent)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(8)
            .background(palette.background, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
        }
        .buttonStyle(.plain)
    }

    // MARK: - Level-Scoped Daily Checklist

    @ViewBuilder
    private func dailyChecklistCard(palette: KotoPalette) -> some View {
        let p = vm.dailyPlan
        let isBeginner = vm.settings.targetJlptLevel.uppercased() == "BEGINNER"
        let levelLabel = vm.activeTargetLevelOption.coreLevelFilter.isEmpty ? "tổng hợp" : vm.activeTargetLevelOption.coreLevelFilter
        let vocabDone = p.reviewedToday >= max(1, p.dailyGoal)
        let kanjiDone = p.kanjiReviewedToday > 0 || p.kanjiDue == 0
        let grammarDone = p.grammarReviewedToday > 0 || p.grammarDue == 0
        let readingDone = p.readingDoneToday > 0
        let totalSteps = isBeginner ? 5 : 4
        let completedSteps = (vocabDone ? 1 : 0) + (kanjiDone ? 1 : 0) + (grammarDone ? 1 : 0) + (readingDone ? 1 : 0)

        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Lộ trình hôm nay (\(levelLabel))")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Text("\(completedSteps)/\(totalSteps)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(completedSteps >= (isBeginner ? 4 : totalSteps) ? palette.good.color : palette.primary)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 3)
                    .background(completedSteps >= (isBeginner ? 4 : totalSteps) ? palette.good.container : palette.primaryContainer, in: Capsule())
            }

            if isBeginner {
                checklistRow(
                    done: false,
                    title: "Làm quen bảng chữ cái Kana",
                    subtitle: "Hiragana & Katakana cơ bản cho người mới",
                    actionTitle: "Học Kana",
                    palette: palette
                ) {
                    vm.openKanaChart()
                }
            }

            checklistRow(
                done: vocabDone,
                title: "Ôn từ vựng \(levelLabel)",
                subtitle: "\(p.reviewedToday)/\(max(1, p.dailyGoal)) thẻ",
                actionTitle: "Ôn từ",
                palette: palette
            ) {
                Task { await vm.startTargetDailyReview() }
            }

            let kanjiNew = vm.activeLevelProgress.map { max(0, $0.kanjiTotal - $0.kanjiMastered) } ?? 0
            let grammarNew = vm.activeLevelProgress.map { max(0, $0.grammarTotal - $0.grammarMastered) } ?? 0
            checklistRow(
                done: kanjiDone,
                title: "Ôn & tập viết Kanji \(levelLabel)",
                subtitle: p.kanjiDue > 0
                    ? "Còn \(p.kanjiDue) chữ đến hạn · đã ôn \(p.kanjiReviewedToday)"
                    : (kanjiNew > 0 ? "0 đến hạn · \(kanjiNew) chữ mới sẵn sàng học" : "Đã ôn \(p.kanjiReviewedToday) chữ hôm nay"),
                actionTitle: "Viết",
                palette: palette
            ) {
                Task { await vm.openKanjiCourse(level: vm.activeTargetLevelOption.coreLevelFilter) }
            }

            checklistRow(
                done: grammarDone,
                title: "Ôn ngữ pháp SRS",
                subtitle: p.grammarDue > 0
                    ? "Còn \(p.grammarDue) mẫu đến hạn"
                    : (grammarNew > 0 ? "0 đến hạn · \(grammarNew) mẫu mới sẵn sàng học" : "Đã ôn \(p.grammarReviewedToday) mẫu hôm nay"),
                actionTitle: "Mở",
                palette: palette
            ) {
                vm.courseSegment = .grammar
                vm.selectedTab = .courses
            }

            checklistRow(
                done: readingDone,
                title: "Đọc hiểu 1 bài Dokkai",
                subtitle: readingDone ? "Đã hoàn thành \(p.readingDoneToday) bài hôm nay" : "Rèn kỹ năng đọc hiểu thực tế",
                actionTitle: "Đọc",
                palette: palette
            ) {
                vm.courseSegment = .reading
                vm.selectedTab = .courses
            }
        }
        .kotoCard(palette, cornerRadius: 16, padding: 14)
    }

    @ViewBuilder
    private func checklistRow(
        done: Bool,
        title: String,
        subtitle: String,
        actionTitle: String,
        palette: KotoPalette,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            HStack(spacing: 10) {
                Image(systemName: done ? "checkmark.circle.fill" : "circle")
                    .font(.title3)
                    .foregroundStyle(done ? palette.good.color : palette.borderStrong)
                VStack(alignment: .leading, spacing: 1) {
                    Text(title)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(palette.textPrimary)
                        .strikethrough(done, color: palette.textMuted)
                    Text(subtitle)
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
                Spacer()
                if !done {
                    Text(actionTitle)
                        .font(.caption.weight(.bold))
                        .foregroundStyle(palette.primary)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 5)
                        .background(palette.primaryContainer, in: Capsule())
                }
            }
        }
        .buttonStyle(.plain)
    }

    // MARK: - 3 KPI Cards

    @ViewBuilder
    private func kpiRow(palette: KotoPalette) -> some View {
        let retentionPct = vm.stats.retentionRate > 0 ? "\(Int((vm.stats.retentionRate * 100).rounded()))%" : "—"

        VStack(spacing: 8) {
            HStack(spacing: 10) {
                kpiCard(
                    icon: "flame.fill",
                    iconColor: palette.favorite,
                    value: "\(vm.stats.streakDays)",
                    label: "Chuỗi ngày",
                    badgeText: vm.dailyPlan.streakFreezes > 0 ? "🛡 \(vm.dailyPlan.streakFreezes)" : nil,
                    palette: palette
                )
                kpiCard(
                    icon: "checkmark.seal.fill",
                    iconColor: palette.good.color,
                    value: "\(vm.stats.masteredCount)",
                    label: "Đã thuộc",
                    badgeText: nil,
                    palette: palette
                )
                kpiCard(
                    icon: "brain.head.profile",
                    iconColor: palette.primary,
                    value: retentionPct,
                    label: "Độ nhớ",
                    badgeText: nil,
                    palette: palette
                )
            }

            if vm.dailyPlan.freezeUsedRecently {
                HStack(spacing: 6) {
                    Image(systemName: "shield.checkered")
                        .foregroundStyle(palette.primary)
                    Text("Khiên bảo vệ chuỗi học vừa được sử dụng để giữ vững chuỗi của bạn!")
                        .font(.caption)
                        .foregroundStyle(palette.textSecondary)
                    Spacer()
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 8)
                .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 10))
            }
        }
    }

    @ViewBuilder
    private func kpiCard(
        icon: String,
        iconColor: Color,
        value: String,
        label: String,
        badgeText: String?,
        palette: KotoPalette
    ) -> some View {
        VStack(spacing: 6) {
            HStack(spacing: 4) {
                Image(systemName: icon)
                    .font(.title3)
                    .foregroundStyle(iconColor)
                if let badgeText {
                    Text(badgeText)
                        .font(.caption2.weight(.bold))
                        .foregroundStyle(palette.primary)
                        .padding(.horizontal, 5)
                        .padding(.vertical, 2)
                        .background(palette.primaryContainer, in: Capsule())
                }
            }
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

// MARK: - Placement Test 2 phút Sheet

private struct PlacementTestSheetView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var questions: [ExamQuestion] = []
    @State private var selectedIndices: [Int32] = []
    @State private var currentIndex = 0
    @State private var result: PlacementResult?
    @State private var isLoading = true

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 16) {
                if isLoading {
                    Spacer()
                    ProgressView("Đang chuẩn bị bài kiểm tra...")
                    Spacer()
                } else if let res = result {
                    Spacer()
                    Image(systemName: "sparkles.rectangle.stack.fill")
                        .font(.system(size: 52))
                        .foregroundStyle(palette.primary)
                    Text("Trình độ gợi ý: \(res.recommendedLevel)")
                        .font(.title2.bold())
                        .foregroundStyle(palette.textPrimary)
                    Text("Đúng \(res.score) / \(res.total) câu")
                        .font(.headline)
                        .foregroundStyle(palette.good.color)
                    Text(res.summaryVi)
                        .font(.subheadline)
                        .foregroundStyle(palette.textSecondary)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal)

                    Button {
                        Task {
                            await vm.applyPlacementResult(res)
                            dismiss()
                        }
                    } label: {
                        Text("Áp dụng lộ trình \(res.recommendedLevel)")
                            .font(.headline)
                            .foregroundStyle(palette.onPrimary)
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 13)
                            .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14))
                    }
                    .buttonStyle(.plain)
                    .padding(.top, 8)
                    Spacer()
                } else if currentIndex < questions.count {
                    let q = questions[currentIndex]
                    HStack {
                        Text("Câu \(currentIndex + 1) / \(questions.count)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                        Text(q.section.uppercased())
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(palette.primary)
                    }
                    ProgressView(value: Double(currentIndex + 1) / Double(max(1, questions.count)))
                        .tint(palette.primary)

                    VStack(spacing: 8) {
                        if !q.passageContext.isEmpty {
                            Text(q.passageContext)
                                .font(.footnote)
                                .foregroundStyle(palette.textSecondary)
                                .multilineTextAlignment(.leading)
                        }
                        Text(q.prompt)
                            .font(.title3.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)
                    }
                    .frame(maxWidth: .infinity)
                    .kotoCard(palette)

                    VStack(spacing: 10) {
                        ForEach(Array(q.options.enumerated()), id: \.offset) { idx, opt in
                            let chosen = selectedIndices.count > currentIndex && selectedIndices[currentIndex] == Int32(idx)
                            Button {
                                if selectedIndices.count > currentIndex {
                                    selectedIndices[currentIndex] = Int32(idx)
                                }
                            } label: {
                                HStack {
                                    Text(opt)
                                        .font(.subheadline.weight(.medium))
                                        .foregroundStyle(palette.textPrimary)
                                        .multilineTextAlignment(.leading)
                                    Spacer()
                                    if chosen {
                                        Image(systemName: "checkmark.circle.fill")
                                            .foregroundStyle(palette.primary)
                                    }
                                }
                                .padding(13)
                                .background(chosen ? palette.primaryContainer : palette.surface, in: RoundedRectangle(cornerRadius: 12))
                                .overlay(RoundedRectangle(cornerRadius: 12).stroke(chosen ? palette.primary : palette.border, lineWidth: 1.2))
                            }
                            .buttonStyle(.plain)
                        }
                    }

                    HStack(spacing: 10) {
                        if currentIndex > 0 {
                            Button("← Trước") {
                                currentIndex -= 1
                            }
                            .buttonStyle(.bordered)
                        }
                        Spacer()
                        if currentIndex + 1 < questions.count {
                            Button("Câu tiếp →") {
                                currentIndex += 1
                            }
                            .buttonStyle(.borderedProminent)
                            .tint(palette.primaryButton)
                            .disabled(selectedIndices.count <= currentIndex || selectedIndices[currentIndex] < 0)
                        } else {
                            Button("Xem kết quả") {
                                Task {
                                    result = await vm.evaluatePlacement(questions: questions, selectedIndices: selectedIndices)
                                }
                            }
                            .buttonStyle(.borderedProminent)
                            .tint(palette.primaryButton)
                            .disabled(selectedIndices.count <= currentIndex || selectedIndices[currentIndex] < 0)
                        }
                    }
                    Spacer()
                } else {
                    Spacer()
                    Text("Chưa tạo được bài kiểm tra đầu vào.")
                        .foregroundStyle(palette.textMuted)
                    Spacer()
                }
            }
            .padding(16)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Placement Test 2 phút")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task {
                let qs = await vm.generatePlacementTestQuestions()
                questions = qs
                selectedIndices = Array(repeating: -1, count: qs.count)
                isLoading = false
            }
        }
    }
}

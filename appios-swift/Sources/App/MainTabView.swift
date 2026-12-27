import SwiftUI

struct MainTabView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        ZStack(alignment: .bottom) {
            if vm.isLoading {
                loadingView(palette: palette)
            } else if let fatal = vm.fatalErrorMessage {
                errorView(message: fatal, palette: palette)
            } else {
                TabView(selection: $vm.selectedTab) {
                    HomeView()
                        .tabItem {
                            Label(AppTab.home.title, systemImage: AppTab.home.systemImage)
                        }
                        .tag(AppTab.home)

                    DictionaryView()
                        .tabItem {
                            Label(AppTab.dictionary.title, systemImage: AppTab.dictionary.systemImage)
                        }
                        .tag(AppTab.dictionary)

                    PracticeView()
                        .tabItem {
                            Label(AppTab.practice.title, systemImage: AppTab.practice.systemImage)
                        }
                        .tag(AppTab.practice)

                    CoursesView()
                        .tabItem {
                            Label(AppTab.courses.title, systemImage: AppTab.courses.systemImage)
                        }
                        .tag(AppTab.courses)

                    StatsView()
                        .tabItem {
                            Label(AppTab.stats.title, systemImage: AppTab.stats.systemImage)
                        }
                        .tag(AppTab.stats)
                }
                .tint(palette.primary)
            }

            if let toast = vm.toastMessage {
                ToastBannerView(message: toast)
                    .padding(.bottom, 74)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
                    .animation(.spring(response: 0.32, dampingFraction: 0.85), value: vm.toastMessage)
            }
        }
        .sheet(isPresented: $vm.quickLookupSheetPresented) {
            QuickLookupSheetView(initialQuery: vm.quickLookupQuery)
                .environmentObject(vm)
        }
    }

    @ViewBuilder
    private func loadingView(palette: KotoPalette) -> some View {
        VStack(spacing: 16) {
            ProgressView()
                .scaleEffect(1.3)
                .tint(palette.primary)
            Text("Đang chuẩn bị dữ liệu KotoJP...")
                .font(.headline)
                .foregroundStyle(palette.textPrimary)
            Text("Từ điển 23.000 mục · 7.115 từ N5–N1 · 2.136 Hán tự · 150 ngữ pháp ngoại tuyến")
                .font(.caption)
                .foregroundStyle(palette.textMuted)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 32)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(palette.background.ignoresSafeArea())
    }

    @ViewBuilder
    private func errorView(message: String, palette: KotoPalette) -> some View {
        VStack(spacing: 14) {
            Image(systemName: "exclamationmark.triangle.fill")
                .font(.system(size: 40))
                .foregroundStyle(palette.accent)
            Text("Không thể khởi động KotoJP")
                .font(.title3.bold())
                .foregroundStyle(palette.textPrimary)
            Text(message)
                .font(.footnote)
                .foregroundStyle(palette.textMuted)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 28)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(palette.background.ignoresSafeArea())
    }
}

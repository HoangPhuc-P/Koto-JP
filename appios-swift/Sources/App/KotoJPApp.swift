import SwiftUI

@main
struct KotoJPApp: App {
    @StateObject private var viewModel = KotoViewModel()

    var body: some Scene {
        WindowGroup {
            MainTabView()
                .environmentObject(viewModel)
                .preferredColorScheme(viewModel.preferredColorScheme)
                .task {
                    await viewModel.bootstrap()
                }
                .onOpenURL { url in
                    if url.scheme?.lowercased() == "kotojp", url.host?.lowercased() == "sync" {
                        viewModel.selectedTab = .stats
                        viewModel.showLanSyncSheet = true
                        Task {
                            await viewModel.syncWithLanQrUri(url.absoluteString)
                        }
                    }
                }
        }
    }
}

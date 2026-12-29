import SwiftUI

@main
struct KotoJPApp: App {
    @StateObject private var viewModel = KotoViewModel()
    @Environment(\.scenePhase) private var scenePhase

    var body: some Scene {
        WindowGroup {
            MainTabView()
                .environmentObject(viewModel)
                .preferredColorScheme(viewModel.preferredColorScheme)
                .task {
                    await viewModel.bootstrap()
                }
                .onChange(of: scenePhase) { newPhase in
                    if newPhase == .active {
                        Task {
                            await viewModel.refreshOnForeground()
                        }
                    }
                }
                .onOpenURL { url in
                    if url.scheme?.lowercased() == "kotojp", url.host?.lowercased() == "sync" {
                        viewModel.handleLanSyncDeepLink(url.absoluteString)
                    }
                }
        }
    }
}

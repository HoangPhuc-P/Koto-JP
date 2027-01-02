import Foundation

extension KotoViewModel {
    func checkForIosUpdate(passive: Bool = false) async {
        if case .checking = updateState { return }
        if !passive {
            updateState = .checking
        }
        do {
            let result = try await GithubAppUpdater.checkLatestUpdate()
            switch result {
            case .upToDate(let version):
                if !passive {
                    updateState = .upToDate(currentVersion: version)
                }
            case .available(let info):
                updateState = .available(info)
                if passive {
                    showToast("Đã có KotoJP v\(info.versionName)!")
                }
            }
        } catch {
            if !passive {
                updateState = .error(error.localizedDescription)
            }
        }
    }
}

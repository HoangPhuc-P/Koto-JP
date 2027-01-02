cask "kotojp" do
  version "4.4.1"
  # Release pipeline placeholder — release.yml replaces sha256 with the real
  # SHA-256 of KotoJP-macos.dmg before publishing to release-meta/homebrew/kotojp.rb.
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v#{version}/KotoJP-macos.dmg"
  name "KotoJP"
  desc "Offline JLPT N5-N1 Japanese learning studio and Vietnamese-Japanese dictionary"
  homepage "https://github.com/HoangPhuc-P/Koto-JP"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: ">= :ventura"

  app "KotoJP.app"

  zap trash: [
    "~/Library/Application Support/KotoJP",
    "~/Library/Application Support/vn.kotojp.desktop",
    "~/Library/Caches/vn.kotojp.desktop",
    "~/Library/Preferences/vn.kotojp.desktop.plist",
    "~/Library/Saved Application State/vn.kotojp.desktop.savedState",
  ]
end

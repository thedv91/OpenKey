cask "openkey" do
  version "2.1.0"
  sha256 "43bf18d67b9175e2f67408383cb9a7f1e6f2d20c06390c3a3e2a39d8291c9e8e"

  url "https://github.com/thedv91/OpenKey/releases/download/#{version}/OpenKey#{version}.dmg"
  name "OpenKey"
  desc "Vietnamese input method"
  homepage "https://github.com/thedv91/OpenKey"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :ventura

  app "OpenKey.app"

  uninstall quit: "io.github.thedv91.openkey"

  zap trash: "~/Library/Preferences/io.github.thedv91.openkey.plist"
end

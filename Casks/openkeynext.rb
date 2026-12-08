cask "openkeynext" do
  version "1.0.0"
  sha256 "a6e634da48ca7704eab6b0cae7e641651e0c0c110ea7182a38eb4fb2dc833d1f"

  url "https://github.com/thedv91/OpenKeyNext/releases/download/#{version}/OpenKeyNext#{version}.dmg"
  name "OpenKeyNext"
  desc "Vietnamese input method"
  homepage "https://github.com/thedv91/OpenKeyNext"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :ventura

  app "OpenKeyNext.app"

  uninstall quit: "io.github.thedv91.openkey"

  zap trash: "~/Library/Preferences/io.github.thedv91.openkey.plist"
end

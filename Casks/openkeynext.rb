cask "openkeynext" do
  version "1.1.0"
  sha256 "5fbc637c7905c4b9464fd084d59e4e9b906f455f9fe72cfc83630ed7ed1d8184"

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

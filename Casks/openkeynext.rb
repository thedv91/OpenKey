cask "openkeynext" do
  version "1.0.0"
  sha256 "d090c98a492274c4c20f6fd4288db130c03b7fa715a4d7c0a781a228f75eddad"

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

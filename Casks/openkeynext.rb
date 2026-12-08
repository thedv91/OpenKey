cask "openkeynext" do
  version "1.0.0"
  sha256 "f9ec303ee231116074772cbb2b19a9d18d6d827db7abf35727e9c3085cc093ef"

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

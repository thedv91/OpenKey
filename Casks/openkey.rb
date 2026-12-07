cask "openkey" do
  version "2.0.7"
  sha256 "47bb6a4200d4aac9cf9c27db735451f8d3cf4c8edccbc99f4b45fff40cb55270"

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

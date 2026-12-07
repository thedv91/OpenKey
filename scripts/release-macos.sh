#!/bin/bash
# Build, sign and notarize OpenKeyNext for macOS, and package it as build/OpenKeyNext<version>.dmg.
#
#   TEAM_ID=<Apple team ID> scripts/release-macos.sh
#
# Signing and notarization use the Apple account signed in to Xcode, which needs access to the
# team's cloud-managed Developer ID certificate. No local certificate or password is required.
set -euo pipefail

: "${TEAM_ID:?Set TEAM_ID to the Apple Developer team that signs the release}"

cd "$(dirname "$0")/.."

# GPL-3.0 requires the published source to match the published binary.
if [ -n "$(git status --porcelain)" ]; then
    echo "Commit or stash your changes before building a release." >&2
    exit 1
fi

archive=build/OpenKey.xcarchive
options=build/ExportOptions.plist

rm -rf build
mkdir -p build

echo "==> Archiving"
xcodebuild -quiet \
    -project Sources/OpenKey/macOS/OpenKey.xcodeproj \
    -scheme OpenKey \
    -configuration Release \
    -destination "generic/platform=macOS" \
    -derivedDataPath build/DerivedData \
    -archivePath "$archive" \
    DEVELOPMENT_TEAM="$TEAM_ID" \
    ENABLE_HARDENED_RUNTIME=YES \
    archive

echo "==> Signing and uploading to the notary service"
plutil -create xml1 "$options"
plutil -insert method -string developer-id "$options"
plutil -insert destination -string upload "$options"
plutil -insert signingStyle -string automatic "$options"
plutil -insert teamID -string "$TEAM_ID" "$options"
xcodebuild -exportArchive -allowProvisioningUpdates \
    -archivePath "$archive" -exportPath build/upload -exportOptionsPlist "$options"

echo "==> Waiting for notarization"
# This command fails both while Apple is still processing and when Apple rejects the app.
attempts=0
until xcodebuild -exportNotarizedApp -archivePath "$archive" -exportPath build/dmg > build/notarization.log 2>&1; do
    attempts=$((attempts + 1))
    if [ "$attempts" -ge 60 ]; then
        cat build/notarization.log >&2
        echo "Not notarized after 15 minutes. See Window > Organizer in Xcode for the status." >&2
        exit 1
    fi
    sleep 15
done

app=build/dmg/OpenKeyNext.app
xcrun stapler validate "$app"
spctl --assess --type execute --verbose "$app"

version=$(/usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$app/Contents/Info.plist")
dmg="build/OpenKeyNext$version.dmg"

echo "==> Packaging $dmg"
# The DMG itself is unsigned: the cloud-managed certificate only signs through Xcode, and
# Gatekeeper checks the notarized app inside.
ln -s /Applications build/dmg/Applications
cp LICENSE build/dmg/LICENSE.txt
hdiutil create -quiet -volname "OpenKeyNext $version" -srcfolder build/dmg -format UDZO "$dmg"

shasum -a 256 "$dmg"
echo "After publishing the release, put this version and checksum in Casks/openkeynext.rb."

#!/usr/bin/env bash
# Write the winget manifests for a jef release.
#
#   packaging/winget/render.sh <version> <windows zip> <installer url> <output dir>
#
# The manifests (version, installer, defaultLocale) go to <output dir>, ready for
# `winget validate`, `winget install --manifest` or a pull request to microsoft/winget-pkgs
# (manifests/s/ShateelAhmed/jef/<version>/).
set -euo pipefail

# the file names in a zip: unzip when it is there (not in every Git for Windows), else Python
zip_names() {
    if command -v unzip >/dev/null; then
        unzip -Z1 "$1"
    else
        local py
        py=$(command -v python3 || command -v python) || { echo "need unzip or python to read $1" >&2; return 1; }
        "$py" -c 'import sys, zipfile; print("\n".join(zipfile.ZipFile(sys.argv[1]).namelist()))' "$1" | tr -d '\r'
    fi
}

version=${1:?usage: render.sh <version> <zip> <url> <out dir>}
zip=${2:?zip}
url=${3:?url}
out=${4:?out dir}
id=ShateelAhmed.jef
manifest_version=1.28.0

if command -v sha256sum >/dev/null; then
    sha=$(sha256sum "$zip" | cut -d' ' -f1)
else
    sha=$(shasum -a 256 "$zip" | cut -d' ' -f1)
fi
sha=$(printf '%s' "$sha" | tr '[:lower:]' '[:upper:]')
# where jef.exe sits inside the zip (dist puts it at the top, but do not rely on that)
exe=$(zip_names "$zip" | grep -E '(^|/)jef\.exe$' | head -n 1)
[ -n "$exe" ] || { echo "no jef.exe in $zip" >&2; exit 1; }
exe=${exe//\//\\}

mkdir -p "$out"
cat > "$out/$id.yaml" <<EOF
# yaml-language-server: \$schema=https://aka.ms/winget-manifest.version.$manifest_version.schema.json
PackageIdentifier: $id
PackageVersion: $version
DefaultLocale: en-US
ManifestType: version
ManifestVersion: $manifest_version
EOF

cat > "$out/$id.installer.yaml" <<EOF
# yaml-language-server: \$schema=https://aka.ms/winget-manifest.installer.$manifest_version.schema.json
PackageIdentifier: $id
PackageVersion: $version
InstallerType: zip
NestedInstallerType: portable
NestedInstallerFiles:
  - RelativeFilePath: $exe
    PortableCommandAlias: jef
Dependencies:
  PackageDependencies:
    - PackageIdentifier: Git.Git
Commands:
  - jef
Installers:
  - Architecture: x64
    InstallerUrl: $url
    InstallerSha256: $sha
ManifestType: installer
ManifestVersion: $manifest_version
EOF

cat > "$out/$id.locale.en-US.yaml" <<EOF
# yaml-language-server: \$schema=https://aka.ms/winget-manifest.defaultLocale.$manifest_version.schema.json
PackageIdentifier: $id
PackageVersion: $version
PackageLocale: en-US
Publisher: Shateel Ahmed
PublisherUrl: https://github.com/shateelahmed
PublisherSupportUrl: https://github.com/shateelahmed/jef/issues
PackageName: jef
PackageUrl: https://github.com/shateelahmed/jef
License: MIT
LicenseUrl: https://github.com/shateelahmed/jef/blob/main/LICENSE
ShortDescription: Run git operations across every first-level git repository of a directory
Description: jef finds, checks out, pulls, pushes, merges, rebases, syncs and cleans up branches in all the git repositories of a project at once.
Moniker: jef
Tags:
  - git
  - cli
  - multi-repo
  - microservices
ReleaseNotesUrl: https://github.com/shateelahmed/jef/releases/tag/v$version
ManifestType: defaultLocale
ManifestVersion: $manifest_version
EOF
ls "$out"

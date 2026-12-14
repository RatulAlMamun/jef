#!/usr/bin/env bash
# Write the Scoop manifest for a jef release.
#
#   packaging/scoop/render.sh <version> <windows zip> <zip url> <output file>
#
# The manifest goes in the bucket repository (shateelahmed/scoop-bucket, as bucket/jef.json).
# Its checkver and autoupdate let Scoop's tooling find later releases on its own too.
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

version=${1:?usage: render.sh <version> <zip> <url> <out file>}
zip=${2:?zip}
url=${3:?url}
out=${4:?out file}

if command -v sha256sum >/dev/null; then
    sha=$(sha256sum "$zip" | cut -d' ' -f1)
else
    sha=$(shasum -a 256 "$zip" | cut -d' ' -f1)
fi
zip_names "$zip" | grep -x 'jef.exe' >/dev/null || { echo "jef.exe is not at the top of $zip" >&2; exit 1; }

mkdir -p "$(dirname "$out")"
cat > "$out" <<EOF
{
    "version": "$version",
    "description": "Run git operations across every first-level git repository of a directory",
    "homepage": "https://github.com/shateelahmed/jef",
    "license": "MIT",
    "notes": "jef needs git on PATH.",
    "suggest": {
        "Git": "git"
    },
    "architecture": {
        "64bit": {
            "url": "$url",
            "hash": "$sha"
        }
    },
    "bin": "jef.exe",
    "checkver": "github",
    "autoupdate": {
        "architecture": {
            "64bit": {
                "url": "https://github.com/shateelahmed/jef/releases/download/v\$version/jef-x86_64-pc-windows-msvc.zip"
            }
        },
        "hash": {
            "url": "\$url.sha256"
        }
    }
}
EOF
echo "$out"

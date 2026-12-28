#!/usr/bin/env bash
# publish.sh FILE   puts a finished download into the release for the version in Cargo.toml. Whichever comes first makes the release, and one that is there stays as it is.
set -euo pipefail
tag=v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); name=$(basename "$1"); ls -la "$1"
gh release view "$tag" >/dev/null 2>&1 || gh release create "$tag" --target "$GITHUB_SHA" --title "Real ${tag#v}" --notes "Downloads for Android, iPhone and iPad, and Windows. See https://real-mcp.dev for how to install each one." || gh release view "$tag" >/dev/null
if gh release view "$tag" --json assets --jq '.assets[].name' | grep -qx "$name"; then echo "$tag already has it."; else gh release upload "$tag" "$1"; fi

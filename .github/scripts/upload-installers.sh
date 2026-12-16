#!/usr/bin/env bash
# Gives the installers built by `tauri build` plain names, such as
# Magic-To-Do-1.2.3-macOS-Apple-Silicon.dmg, and attaches them to the release.
#
# Run from the repository root after the build, with:
#   TAG       the release tag, for example v1.2.3
#   TARGET    the Rust target of a macOS build (aarch64-apple-darwin or x86_64-apple-darwin)
#   GH_TOKEN  a token allowed to edit the release
#   DRY_RUN=1 to only rename, without uploading
set -euo pipefail
shopt -s nullglob

version="${TAG#v}"
name="Magic-To-Do-$version"
bundle="src-tauri/target/${TARGET:+$TARGET/}release/bundle"
out="src-tauri/target/installers"
rm -rf "$out"
mkdir -p "$out"

# copy <bundle folder> <extension> <new name>: exactly one file must match.
copy() {
  local files=("$bundle/$1/"*"$version"*".$2")
  if [ "${#files[@]}" -ne 1 ]; then
    echo "Expected one .$2 file for $version in $bundle/$1, found ${#files[@]}." >&2
    exit 1
  fi
  cp "${files[0]}" "$out/$3"
}

case "${RUNNER_OS:-$(uname -s)}-${TARGET:-}" in
  macOS-aarch64-apple-darwin | Darwin-aarch64-apple-darwin)
    copy dmg dmg "$name-macOS-Apple-Silicon.dmg"
    ;;
  macOS-x86_64-apple-darwin | Darwin-x86_64-apple-darwin)
    copy dmg dmg "$name-macOS-Intel.dmg"
    ;;
  Windows-* | MINGW*-* | MSYS*-*)
    copy nsis exe "$name-Windows-Setup.exe"
    ;;
  Linux-*)
    copy appimage AppImage "$name-Linux.AppImage"
    copy deb deb "$name-Linux.deb"
    copy rpm rpm "$name-Linux.rpm"
    ;;
  *)
    echo "Unknown platform: ${RUNNER_OS:-$(uname -s)} ${TARGET:-}" >&2
    exit 1
    ;;
esac

ls -l "$out"
if [ "${DRY_RUN:-}" = 1 ]; then
  exit 0
fi
gh release upload "$TAG" "$out"/* --clobber

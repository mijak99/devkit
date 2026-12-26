#!/bin/sh
# Installs devkit for the current user on macOS or Linux, in ~/.local/bin:
#
#   curl -fsSL https://github.com/mijak99/devkit/releases/latest/download/install.sh | sh
#
# DEVKIT_VERSION names a version to install instead of the latest release.
# How it works: docs/design/install.md

# Everything is in main, called on the last line, so that a script that arrived
# only in part does nothing.
main() {
  set -eu
  repo=https://github.com/mijak99/devkit
  dir=${HOME:?is not set}/.local/bin

  case $(uname -s) in
    Linux) os=unknown-linux-musl ;;
    Darwin) os=apple-darwin ;;
    MINGW* | MSYS* | CYGWIN*) fail "on Windows, use the PowerShell command: $repo#install" ;;
    *) os= ;;
  esac
  arch=$(uname -m)
  case $arch in
    x86_64 | amd64) cpu=x86_64 ;;
    arm64 | aarch64) cpu=aarch64 ;;
    *) cpu= ;;
  esac
  # A shell under Rosetta calls an Apple silicon Mac x86_64.
  if [ "$os" = apple-darwin ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
    cpu=aarch64
  fi
  target=$cpu-$os
  case $target in
    x86_64-unknown-linux-musl | x86_64-apple-darwin | aarch64-apple-darwin) ;;
    *) fail "there is no devkit binary for $(uname -s) on $arch. To build it from source, see $repo#build" ;;
  esac

  wanted=${DEVKIT_VERSION:-}
  wanted=${wanted#v}
  if [ -z "$wanted" ]; then
    from=$repo/releases/latest/download
  elif printf '%s\n' "$wanted" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+'; then
    from=$repo/releases/download/v$wanted
  else
    fail "DEVKIT_VERSION is '$wanted', not a version such as 1.2.0"
  fi

  staged=
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp" ${staged:+"$staged"}' EXIT
  trap 'exit 1' HUP INT TERM

  download "$from/SHA256SUMS" "$tmp/SHA256SUMS" ||
    fail "cannot get the checksums of ${wanted:-the latest release}. Does it have binaries? See $repo/releases"
  line=$(grep -E "^[0-9a-f]{64}  devkit-[0-9]+\.[0-9]+\.[0-9]+-$target\.tar\.gz$" "$tmp/SHA256SUMS" | head -n 1)
  [ -n "$line" ] || fail "the release has no checksum for a $target archive. See $repo/releases"
  sum=${line%% *}
  archive=${line##* }
  name=${archive%.tar.gz}
  version=${name#devkit-}
  version=${version%-"$target"}

  echo "Downloading devkit $version for $target"
  download "$repo/releases/download/v$version/$archive" "$tmp/$archive" || fail "cannot download $archive"
  if command -v sha256sum >/dev/null; then
    actual=$(sha256sum "$tmp/$archive")
  elif command -v shasum >/dev/null; then
    actual=$(shasum -a 256 "$tmp/$archive")
  else
    fail "cannot check the download: neither sha256sum nor shasum is installed"
  fi
  [ "${actual%% *}" = "$sum" ] ||
    fail "the checksum of $archive does not match the published one; nothing was installed"
  tar -xzf "$tmp/$archive" -C "$tmp"

  # Beside the target, so that the last step is a rename, and run from there,
  # since programs may not be allowed to run from the temporary folder.
  mkdir -p "$dir"
  [ ! -d "$dir/devkit" ] || fail "$dir/devkit is a folder"
  staged=$dir/.devkit-new-$$
  cp "$tmp/$name/devkit" "$staged"
  chmod 755 "$staged"
  reported=$("$staged" --version </dev/null) || fail "the downloaded devkit does not run on this machine"
  [ "$reported" = "devkit $version" ] || fail "the downloaded binary reports '$reported', not devkit $version"
  mv -f "$staged" "$dir/devkit"
  echo "Installed devkit $version: $dir/devkit"

  case :$PATH: in
    *:"$dir":*) ;;
    *)
      echo "$dir is not on your PATH. Add this line to your shell's startup file, such as ~/.profile or ~/.zshrc:"
      echo '  export PATH="$HOME/.local/bin:$PATH"'
      ;;
  esac
  first=$(command -v devkit || true)
  if [ -n "$first" ] && [ "$first" != "$dir/devkit" ]; then
    echo "Note: another devkit comes first on your PATH: $first"
  fi
}

# --proto also holds for redirects.
download() {
  curl -fsSL --proto '=https' -o "$2" "$1"
}

fail() {
  echo "devkit install: $1" >&2
  exit 1
}

main "$@"

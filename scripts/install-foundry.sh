#!/usr/bin/env bash
# Installe anvil, cast et forge à une version figée, depuis la release GitHub.
# Usage : scripts/install-foundry.sh [dossier]   (défaut : ~/.foundry/bin)
set -euo pipefail
VERSION="v1.5.1"
DEST="${1:-$HOME/.foundry/bin}"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) TARGET=linux_amd64 ;;
  Linux-aarch64) TARGET=linux_arm64 ;;
  Darwin-arm64) TARGET=darwin_arm64 ;;
  Darwin-x86_64) TARGET=darwin_amd64 ;;
  *) echo "plateforme non gérée : $(uname -sm)" >&2; exit 1 ;;
esac
URL="https://github.com/foundry-rs/foundry/releases/download/${VERSION}/foundry_${VERSION}_${TARGET}.tar.gz"
mkdir -p "$DEST"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$URL" -o "$tmp/foundry.tar.gz"
tar -xzf "$tmp/foundry.tar.gz" -C "$tmp"
install -m 0755 "$tmp/anvil" "$tmp/cast" "$tmp/forge" "$DEST/"
"$DEST/anvil" --version | head -1
echo "Ajoutez $DEST à votre PATH."

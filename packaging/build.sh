#!/usr/bin/env bash
# Builds the .tar.gz, .deb and .rpm of the current version into dist/, with their checksums.
set -euo pipefail
cd "$(dirname "$0")/.."

tauri_cli=2.13.1
name=basic-chinese-practice
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
bundles=target/release/bundle

npm --prefix ui ci
npm --prefix ui run build
rm -rf dist "$bundles"
npx --yes "@tauri-apps/cli@$tauri_cli" build --ci --bundles deb,rpm

folder=$name-$version-linux-x86_64
mkdir -p "dist/$folder"
cp "target/release/$name" "packaging/$name.desktop" LICENSE "dist/$folder/"
cp src-tauri/icons/icon.png "dist/$folder/$name.png"
cp content/strokes-LICENSE.txt ui/src/assets/fonts/LICENSE.txt "dist/$folder/"
mv "dist/$folder/LICENSE.txt" "dist/$folder/fonts-LICENSE.txt"
tar -C dist --owner=0 --group=0 -czf "dist/$folder.tar.gz" "$folder"
rm -r "dist/$folder"

cp "$bundles"/deb/*.deb "dist/${name}_${version}_amd64.deb"
cp "$bundles"/rpm/*.rpm "dist/$name-$version-1.x86_64.rpm"

sum=$(sha256sum "dist/$folder.tar.gz" | cut -d' ' -f1)
sed -e "s/^pkgver=.*/pkgver=$version/" -e "s/^sha256sums=.*/sha256sums=('$sum')/" \
  packaging/PKGBUILD > dist/PKGBUILD
cd dist
sha256sum -- * > SHA256SUMS

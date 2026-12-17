# Maintainer: Gitkey Contributors
pkgname=gitkey
pkgver=0.1.0
pkgrel=1
pkgdesc="A minimal, keyboard-first TUI Git client for Linux and macOS"
arch=('x86_64' 'aarch64')
url="https://github.com/no-vici/gitkey"
license=('GPL-3.0-or-later')
depends=('git' 'gcc-libs')
makedepends=('cargo')

build() {
    cd "$startdir"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR=target
    cargo build --release --locked
}

package() {
    cd "$startdir"
    install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
    install -Dm644 "assets/gitkey.svg" "$pkgdir/usr/share/icons/hicolor/scalable/apps/gitkey.svg"
    install -Dm644 "README.md" "$pkgdir/usr/share/doc/$pkgname/README.md"
}

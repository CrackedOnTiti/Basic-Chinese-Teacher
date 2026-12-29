For 64-bit Linux. It needs WebKitGTK 4.1: Ubuntu 24.04, Debian 13, Fedora 40 or later, or Arch.

- **Debian, Ubuntu, Mint:** `sudo apt install ./basic-chinese-practice_*_amd64.deb`
- **Fedora:** `sudo dnf install ./basic-chinese-practice-*.x86_64.rpm`
- **Arch:** put `PKGBUILD` in an empty folder and run `makepkg -si` there
- **Anything else:** unpack the `.tar.gz` and run `./basic-chinese-practice`

Check a download with `sha256sum -c SHA256SUMS --ignore-missing`. Your progress stays in `~/.local/share/basic-chinese-practice` when you update.

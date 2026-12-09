<h1 align="center">Wakey</h1>

<p align="center">
  Keep your Mac running with the lid closed — from the menu bar, with Touch ID.
</p>

<p align="center">
  <a href="https://github.com/morixxfoxdata/wakey/releases/latest"><b>Download</b></a>
  ·
  English | <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="docs/images/menu-off.png" width="300" alt="Wakey menu while off">
  <img src="docs/images/menu-on.png" width="300" alt="Wakey menu while on, 1:30 left">
</p>

Close the lid and your build, download or server keeps going. It turns itself
off when the timer ends, when the battery drops to 20%, or when you quit.

## Install

1. Download `Wakey-<version>.dmg` from
   [Releases](https://github.com/morixxfoxdata/wakey/releases/latest).
2. Drag **Wakey** into **Applications** and open it.

macOS 13 or later, Apple silicon or Intel. Signed and notarized by Apple.

## Use

Click the eye in the menu bar. The menu is in Japanese for now:

| Menu | Meaning |
|---|---|
| 蓋閉じモードを開始 | Start lid-closed mode: no limit, or 1 / 2 / 4 / 8 hours |
| 停止 | Stop |
| バッテリー20%以下で自動解除 | Auto-off at 20% battery |
| Touch IDを使えるようにする… | Set up Touch ID |
| 終了 | Quit (also turns the mode off) |

While on, the eye opens and the time left shows next to it.

**Touch ID:** choose **Touch IDを使えるようにする…** once and enter your
password. After that, turning the mode on asks for Touch ID instead of your
password. ([What this setup changes](SECURITY.md#what-the-sudoers-rule-allows))

> [!NOTE]
> Your Mac keeps running in a bag too, so it can get warm. Use a timer when you
> carry it. The screen still turns off as usual.

## Uninstall

Quit Wakey from its menu and delete it from Applications. If you set up
Touch ID, also run `sudo rm /etc/sudoers.d/wakey`.

If Wakey ever quits unexpectedly while on, open it again and choose 停止.

---

[Security](SECURITY.md) · [MIT License](LICENSE)

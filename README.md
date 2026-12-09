# Wakey

English | [日本語](README.ja.md)

Keep your Mac running with the lid closed — from the menu bar, with Touch ID.

Close the lid and your build, download, or server keeps going. No external
display, no Terminal commands to remember, and it turns itself off when you
are done.

- **One click on, auto off.** Run it indefinitely or for 1, 2, 4 or 8 hours.
- **Battery guard.** Switches off when the battery drops to 20%.
- **Never left on by mistake.** Quitting Wakey turns the mode off too.
- **Touch ID.** Confirm with your fingerprint instead of typing a password.
- **Tiny.** About 1 MB, 0% CPU while idle, Apple silicon and Intel.

## Install

1. Download `Wakey-<version>.dmg` from
   [Releases](https://github.com/morixxfoxdata/wakey/releases/latest).
2. Open it and drag **Wakey** into **Applications**.
3. Launch Wakey. An eye icon appears in the menu bar.

Requires macOS 13 or later. Wakey is signed and notarized by Apple, so it
opens without warnings. To check your download, see [SECURITY.md](SECURITY.md).

To start Wakey at login: **System Settings → General → Login Items → +** and
pick Wakey.

## How to use

Click the eye icon in the menu bar.

| Menu item | What it does |
|---|---|
| 蓋閉じモードを開始 (Start lid-closed mode) | Choose 無期限 (no limit), 1時間 (1 hour), 2時間, 4時間 or 8時間 |
| 停止 (Stop) | Let the Mac sleep normally again |
| バッテリー20%以下で自動解除 (Auto-off at 20% battery) | On by default |
| Touch IDを使えるようにする… (Set up Touch ID…) | One-time setup, see below |
| 終了 (Quit) | Turns the mode off, then quits |

> The menu is currently in Japanese. The English in parentheses is what each
> item means.

While the mode is on, the eye is open, and the menu bar shows the time left
(for example `45m` or `1:30`).

### Touch ID

Without setup, macOS asks for your administrator password each time you turn
the mode on. To use Touch ID instead, choose **Touch IDを使えるようにする…**
once and enter your password. From then on, turning the mode on asks for
Touch ID. Turning it off never asks.

This setup adds a small system rule that lets Wakey change this one setting.
[What exactly it allows](SECURITY.md#what-the-sudoers-rule-allows).

## Good to know

- **Heat and battery.** Your Mac keeps running in a bag, too. Use a timer and
  keep the battery guard on when you carry it.
- **The screen still turns off** after the time set in System Settings. Only
  the Mac itself stays awake.
- **Just want the Mac awake with the lid open?** You don't need Wakey: use
  System Settings, or run `caffeinate` in Terminal.

## Troubleshooting

**The Mac still sleeps when I close the lid.** Open the menu and check that it
says オン (on). You can also run:

```sh
pmset -g | grep SleepDisabled
```

`1` means the mode is on, `0` means off.

**Wakey crashed or was force-quit while the mode was on.** The mode stays on.
Start Wakey again — it shows the mode as on, and you can stop it from the menu.
Or run `sudo pmset -a disablesleep 0`.

## Uninstall

1. Quit Wakey from its menu (this turns the mode off).
2. Delete Wakey from Applications.
3. If you set up Touch ID, remove its rule:

   ```sh
   sudo rm /etc/sudoers.d/wakey
   ```

## Build from source

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
SIGN_ID=- ./scripts/bundle.sh
open dist/Wakey.app
```

Needs Rust and Xcode Command Line Tools. Apps you build yourself are signed
locally and run only on your Mac. Official releases are signed and notarized by
the maintainer.

## Security

Report vulnerabilities privately — see [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE)

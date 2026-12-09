# Wakey

蓋を閉じてもMacを動かし続けるための、Rust製メニューバー常駐アプリ。

- バイナリ約900KB、待機時CPU 0%、メモリ約13MB
- 蓋閉じモード（`pmset -a disablesleep 1`）をメニューバーから開始・停止
  - 無期限／1・2・4・8時間のタイマーで自動的にオフ（戻し忘れ防止）
  - バッテリー20%以下で自動解除
  - 終了時にもオフに戻す
  - 起動時に既にオンなら、その状態を引き継いで表示
- 蓋閉じモード中は放置によるスリープも起きない。画面の消灯はシステム設定に従う

普通のスリープ防止（蓋を開けたまま放置）は、システム設定か `caffeinate` で足りるため持たない。

## インストール

[Releases](https://github.com/morixxfoxdata/wakey/releases) から `Wakey-<version>.dmg` をダウンロードし、`Wakey.app` を Applications にドラッグ。
ダウンロードの検証方法は [SECURITY.md](SECURITY.md) を参照。

## ビルド

```sh
./scripts/bundle.sh          # dist/Wakey.app ができる
cp -R dist/Wakey.app /Applications/
```

## 配布用 DMG

```sh
./scripts/dmg.sh             # dist/Wakey-<version>.dmg
```

- Apple silicon と Intel のユニバーサルバイナリ
- キーチェーンの「Developer ID Application」証明書で署名（Hardened Runtime + タイムスタンプ）
- DMG の中身は `Wakey.app` と `Applications` へのショートカット
- バージョンは `Cargo.toml` の `version`、バンドルIDは環境変数 `BUNDLE_ID`（既定 `local.wakey`）

### 公証（notarization）

公証しないと、ダウンロードした他のMacでは Gatekeeper に開くのを止められる。
初回だけ App 用パスワード（appleid.apple.com で発行）を登録する:

```sh
xcrun notarytool store-credentials wakey-notary \
  --apple-id <Apple ID> --team-id <Team ID> --password <App用パスワード>
```

以後は次で、署名・公証・stapleまで通しで行う:

```sh
NOTARY_PROFILE=wakey-notary ./scripts/dmg.sh
```

## Touch ID

メニューの「Touch IDを使えるようにする…」を一度押すと、管理者パスワードを1回だけ聞かれ、
次の1行だけの sudoers ルールが `/etc/sudoers.d/wakey` に入る（`visudo -c` で検査してから配置）。

```
<ユーザー名> ALL=(root) NOPASSWD: /usr/bin/pmset -a disablesleep 0, /usr/bin/pmset -a disablesleep 1
```

以後、オンにするときは Touch ID（失敗時はログインパスワード）で認証する。
オフにする操作（停止・タイマー切れ・バッテリー低下・終了）は認証なしで即座に行う。

- 設定前は、オンにするたびに管理者パスワードのダイアログが出る
- 許可されるのは上の2つのコマンドだけ。`pmset` のほかの操作には使えない
- Touch ID はアプリ側の確認。同じユーザーで動く他のプログラムは、認証なしでこの2コマンドを実行できる
- 元に戻すには `sudo rm /etc/sudoers.d/wakey`

## ログイン時に起動

システム設定 → 一般 → ログイン項目 に `Wakey.app` を追加。

## テスト

```sh
cargo test --release
```

## ライセンス

MIT

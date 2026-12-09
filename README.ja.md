<h1 align="center">Wakey</h1>

<p align="center">
  蓋を閉じてもMacを動かし続ける、メニューバーのアプリ。Touch IDで切り替えられます。
</p>

<p align="center">
  <a href="https://github.com/morixxfoxdata/wakey/releases/latest"><b>ダウンロード</b></a>
  ·
  <a href="README.md">English</a> | 日本語
</p>

<p align="center">
  <img src="docs/images/menu-off.png" width="300" alt="オフのときのメニュー">
  <img src="docs/images/menu-on.png" width="300" alt="オンのときのメニュー（残り1:30）">
</p>

蓋を閉じても、ビルドやダウンロード、サーバーは止まりません。タイマーが切れたとき、バッテリーが20%まで減ったとき、アプリを終了したときに自動でオフになります。

## インストール

1. [Releases](https://github.com/morixxfoxdata/wakey/releases/latest) から `Wakey-<バージョン>.dmg` をダウンロードします。
2. **Wakey** を **アプリケーション** にドラッグして開きます。

macOS 13以降、Apple silicon・Intelの両方に対応しています。Appleの公証を受けています。

## 使い方

メニューバーの目のアイコンをクリックし、「蓋閉じモードを開始」から時間（無期限、1・2・4・8時間）を選びます。オンの間は目が開き、横に残り時間が出ます。

**Touch ID:** 「Touch IDを使えるようにする…」を一度だけ選んでパスワードを入力すると、以後はパスワードの代わりにTouch IDでオンにできます。（[この設定で変わること](SECURITY.md#what-the-sudoers-rule-allows)、英語）

> [!NOTE]
> カバンの中でもMacは動き続けるので、熱を持つことがあります。持ち運ぶときはタイマーを使ってください。画面はいつもどおり消えます。

## アンインストール

メニューから「終了」を選び、アプリケーションからWakeyを削除します。Touch IDの設定をした場合は、`sudo rm /etc/sudoers.d/wakey` も実行してください。

オンのままWakeyが落ちたときは、もう一度開いて「停止」を選んでください。

---

[セキュリティ](SECURITY.md) · [MITライセンス](LICENSE)

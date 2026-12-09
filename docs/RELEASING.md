# 開発・リリース手順（メンテナ用）

## 構成

| ファイル | 役割 |
|---|---|
| `src/main.rs` | メニューバーUI、タイマー、バッテリー監視 |
| `src/lid.rs` | `pmset -a disablesleep` の切り替え、sudoersルールの設置、バッテリー残量 |
| `src/auth.rs` | Touch ID（LocalAuthentication） |
| `scripts/bundle.sh` | ユニバーサルビルド、アイコン生成、`.app` 作成、署名 |
| `scripts/dmg.sh` | DMG作成、署名、公証、staple |
| `scripts/make-icon.swift` | アプリアイコン（1024px PNG）の描画 |

## 開発

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin   # 初回のみ
cargo test --release
./scripts/bundle.sh && open dist/Wakey.app
```

`bundle.sh` はキーチェーンの「Developer ID Application」証明書で署名する。
ad-hoc署名で試すだけなら `SIGN_ID=- ./scripts/bundle.sh`。

## リリース

公証は Apple Developer Program のアカウント（Developer ID証明書と公証用の認証情報）が必要なため、メンテナのMacでのみ行う。

### 初回のみ: 公証用の認証情報を登録

```sh
xcrun notarytool store-credentials wakey-notary \
  --apple-id <Apple ID> --team-id <Team ID> --password <App用パスワード>
```

App用パスワードは appleid.apple.com で発行する。

### 毎回の手順

1. `Cargo.toml` の `version` を上げてコミット、push
2. 作業ツリーがクリーンな状態でDMGを作る（署名・公証・stapleまで通し）

   ```sh
   NOTARY_PROFILE=wakey-notary ./scripts/dmg.sh
   (cd dist && shasum -a 256 Wakey-<version>.dmg > Wakey-<version>.dmg.sha256)
   ```

3. 署名付きタグを作ってpush

   ```sh
   git tag -s v<version> -m "Wakey <version>"
   git push origin v<version>
   ```

4. Releaseを作成（DMGとチェックサムを最初から添付する）

   ```sh
   gh release create v<version> dist/Wakey-<version>.dmg dist/Wakey-<version>.dmg.sha256 \
     --verify-tag --title "Wakey <version>" --notes-file <notes.md>
   ```

## リポジトリの保護設定

- `main`: 削除禁止、強制push禁止、署名付きコミット必須（管理者も例外なし）
- タグ `v*`: 削除・移動禁止
- Releaseはimmutable（公開後に添付ファイルを変更できない）。間違えたら新しいバージョンで出し直す
- Secret scanning + Push protection、Dependabot、非公開の脆弱性報告がオン
- Actionsは GitHub 公式アクションのみ許可、トークンは読み取り専用

## README のスクリーンショット

`docs/images/menu-off.png` と `menu-on.png` は実機のメニューを撮影し、アイコンとメニュー以外を無地の背景に差し替えたもの。
メニューの文言やアイコンを変えたら撮り直す。

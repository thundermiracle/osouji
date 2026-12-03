# Osouji

<p align="center">
  <img src="src-tauri/icons/icon.svg" alt="Osouji のアイコン" width="96" height="96" />
</p>

Mac の要らないファイルを探して、まとめてゴミ箱に入れるアプリです。

![スキャンしてから、開発ツールのキャッシュでおすすめの項目を選び、ゴミ箱に入れるまで](docs/demo.gif)

## インストール

1. [最新のリリース](https://github.com/thundermiracle/osouji/releases/latest)の **Assets** から `Osouji_<バージョン>_universal.dmg` をダウンロードします。Apple シリコンでも Intel でも動きます。
2. DMG を開き、`Osouji.app` を `/Applications` にドラッグします。

Apple の公証を受けていないため、macOS が開くのを止めたときは次を実行してください。

```sh
xattr -dr com.apple.quarantine /Applications/Osouji.app
```

## 使い方

起動するとスキャンし、消しても困らないものを選択した状態で並べます。選び直して「ゴミ箱に入れる」を押します（完全に削除することもできます）。ディスクが空くのは、ゴミ箱を空にしたときです。

| カテゴリ                 | 探すもの                                                              | 最初から選択                     |
| ------------------------ | --------------------------------------------------------------------- | -------------------------------- |
| アプリのキャッシュ       | `~/Library/Caches`                                                    | Apple のもの以外                 |
| 開発ツールのキャッシュ   | npm・pnpm・Cargo・Homebrew などのキャッシュ                           | ツールが分かるもの（一部を除く） |
| Docker                   | ビルドキャッシュと、どのコンテナも使っていないイメージ                | ビルドキャッシュ                 |
| アプリとツールの残りもの | Homebrew の古いバージョン、Kiro CLI の更新の残り、Chrome の AI モデル | Chrome の AI モデル以外          |
| ログ                     | `~/Library/Logs`                                                      | すべて                           |
| 開発プロジェクト         | 選んだフォルダの中の `node_modules`・`target`・`.venv` など           | なし                             |
| ダウンロード             | `~/Downloads`                                                         | なし                             |
| アプリケーション         | アプリと、`~/Library` に残るその設定など                              | なし                             |

## 知っておくこと

- ゴミ箱に入れたものは、ゴミ箱から元の場所へドラッグすれば戻せます。
- Docker と Homebrew の古いバージョンはコマンドで消すので、ゴミ箱には入らず完全に削除されます。Docker は Docker Desktop が起動しているときだけスキャンできます。
- 開発プロジェクトは、初めて開いたときに探すフォルダを選びます。
- ダウンロードは、初めてスキャンするときに macOS が許可を求めます。
- 起動中のアプリ、Apple のアプリ、この Mac の別のアカウントのアプリは選べません。App Store などで入れたアプリは、消すときに Finder が管理者のパスワードを求めます。初めてのときは、Osouji が Finder を操作してよいかも macOS が尋ねます。
- 消す直前に、スキャンしたときと同じものかを確かめ直します。`~/Documents` などの大事な場所や、リンクの先は消しません。

## 開発

Tauri 2・React・TypeScript・Rust で作っています。

```sh
pnpm install
pnpm tauri:dev               # アプリとして起動
pnpm dev                     # 画面だけをブラウザで開く（ダミーデータ）
pnpm run ci                  # push する前に通す
pnpm run package:macos:dmg   # Apple シリコンと Intel の両方で動く DMG を作る
```

本物のファイルに触れずに試すときは、テスト用フォルダを `OSOUJI_HOME` に指定します。

```sh
scripts/make-fixture.sh /tmp/osouji-fixture
OSOUJI_HOME=/tmp/osouji-fixture pnpm tauri:dev
```

main に push すると、Release Please がリリースのプルリクエストを作ります。それをマージすると、DMG 付きのリリースができます。

## ライセンス

[MIT](LICENSE)

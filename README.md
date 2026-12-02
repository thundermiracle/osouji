# Osouji

Mac の不要なファイルを探して、まとめてゴミ箱に入れるアプリです。Tauri 2 + React + TypeScript + Rust で作っています。

## 探すもの

| カテゴリ               | 場所                                                                                           | 最初から選択するもの                                                                               |
| ---------------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| アプリのキャッシュ     | `~/Library/Caches` の直下（開発ツールのものを除く）                                            | Apple のもの（`com.apple.*`、`CloudKit` など）以外                                                 |
| 開発ツールのキャッシュ | `~/.npm`、pnpm のストア、`~/.cargo/registry`、`~/Library/Caches/Homebrew`、`~/.cache` の中など | ツールが分かるもの。Maven・Go・Hugging Face・Playwright と、どのツールのものか分からないものは除く |
| ログ                   | `~/Library/Logs` の直下                                                                        | すべて                                                                                             |
| 開発プロジェクト       | `~/Code`、`~/Projects` などの下の `node_modules`、`target`、`.venv` など                       | なし（「30日以上触っていないものを選択」ボタンあり）                                               |
| ダウンロード           | `~/Downloads` の直下                                                                           | なし（「インストーラなどを選択」「90日以上前に追加したものを選択」ボタンあり）                     |

`node_modules` は隣に `package.json` が、`target` は隣に `Cargo.toml` か `pom.xml` があるときだけ数えます。ほかの名前と目印のファイルは `src-tauri/src/domain/artifact_rule.rs` に、開発ツールのキャッシュの場所は `src-tauri/src/domain/dev_cache_rule.rs` にあります。

ダウンロードは macOS の許可が要るので、カテゴリを開いて「スキャンする」を押したときに初めてスキャンします。一度スキャンできれば、次からは起動したときにスキャンします。拒否したときは「システム設定を開く」から許可できます。日付は Finder の「追加日」で比べるので、昨日 zip から展開したフォルダは、中のファイルが古くても新しいものとして扱います。

標準ではゴミ箱に入れます。ゴミ箱は `NSFileManager` で使うため Finder の「戻す」は出ませんが、ゴミ箱から元の場所へドラッグすれば戻せます。確認のうえで完全に削除することもできます。

## 安全のための仕組み

- 画面から Rust 側へはパスではなく ID だけを送ります。Rust 側は直前のスキャンで見つけた ID しか受け付けません。
- 消す直前にもう一度確かめます。
  - そのカテゴリの場所の中にあること。パスは要素ごとに比べ、`..` を含むパスや、`~/Library/Caches` のような場所そのものは拒否します。
  - `~/Documents` や `~/Library/Application Support` などを含まないこと。
  - スキャンしたときの条件をまだ満たしていること。キャッシュなら `~/Library/Caches` の直下、開発ツールのキャッシュなら決まった場所そのもの（`~/.cargo/registry` は消しても `~/.cargo/bin` は消さない）、プロジェクトなら目印のファイルが隣にあることです。
- シンボリックリンクはたどりません。リンクを消すときはリンクだけを消します。
- 1件失敗しても残りは続け、失敗した理由を表示します。

## 開発

```sh
pnpm install
pnpm tauri:dev   # アプリとして起動
pnpm dev         # 画面だけをブラウザで開く（Rust 側の代わりにダミーデータ）
pnpm run ci      # Biome・tsc・Vitest・ビルドと、cargo fmt・clippy・cargo test
```

### テスト用フォルダで試す

`OSOUJI_HOME` を設定すると、ホームフォルダの代わりにそのフォルダを探します（プロジェクトもその中の `Code` などから探します）。`OSOUJI_PROJECT_ROOTS`（`:` 区切り）はプロジェクトを探す場所を変えます。どちらかが設定されている間は、サイドバーに「テスト用フォルダを使用中」と表示します。

```sh
scripts/make-fixture.sh /tmp/osouji-fixture
OSOUJI_HOME=/tmp/osouji-fixture pnpm tauri:dev
```

### 実際のホームフォルダを読むだけのテスト

何も消さずに、このMacで見つかるものとかかった時間を表示します。

```sh
cargo test --manifest-path src-tauri/Cargo.toml --release -- --ignored --nocapture scans_this_mac
```

## ビルド

```sh
pnpm tauri:build   # src-tauri/target/release/bundle/macos/Osouji.app
```

アドホック署名のため、ビルドし直すと macOS が別のアプリとみなし、フォルダへのアクセス許可を求め直すことがあります。

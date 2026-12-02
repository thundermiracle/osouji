# Osouji

Mac の不要なファイルを探して、まとめてゴミ箱に入れるアプリです。Tauri 2 + React + TypeScript + Rust で作っています。

![スキャンしてから、開発ツールのキャッシュでおすすめの項目を選び、ゴミ箱に入れるまで](docs/demo.gif)

起動するとすべてのカテゴリをスキャンし、消しても困らないものを選んだ状態で並べます。選び直してゴミ箱に入れられます（画面はダミーデータです）。

## ダウンロードとインストール

1. 最新のリリース <https://github.com/thundermiracle/osouji/releases/latest> を開きます。
2. **Assets** から `Osouji_<バージョン>_universal.dmg` をダウンロードします。Apple シリコンの Mac でも Intel の Mac でも動きます。
3. DMG を開き、`Osouji.app` を `/Applications` にドラッグします。
4. 「アプリケーション」から Osouji を開きます。

Apple の公証を受けていないため、macOS が開くのを止めたときは、次のコマンドでダウンロードしたものの印を外してください。

```sh
xattr -dr com.apple.quarantine /Applications/Osouji.app
```

## 探すもの

| カテゴリ                 | 場所                                                                                                                                                                  | 最初から選択するもの                                                                               |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| アプリのキャッシュ       | `~/Library/Caches` の直下（開発ツールのものを除く）                                                                                                                   | Apple のもの（`com.apple.*`、`CloudKit` など）以外                                                 |
| 開発ツールのキャッシュ   | `~/.npm`、pnpm のストア、`~/.cargo/registry`、`~/Library/Caches/Homebrew`、`~/.cache` の中など                                                                        | ツールが分かるもの。Maven・Go・Hugging Face・Playwright と、どのツールのものか分からないものは除く |
| Docker                   | Docker Desktop のディスクイメージの中（`docker` コマンドで調べます）                                                                                                  | ビルドキャッシュ（どのコンテナも使っていないイメージは除く）                                       |
| アプリとツールの残りもの | 一時フォルダの `kiro-cli-download*`、`~/Library/Application Support/Google/Chrome/OptGuideOnDeviceModel` など、Homebrew の古いバージョン（`brew cleanup` で調べます） | Kiro CLI の残りと Homebrew の古いバージョン（Chrome の AI モデルは除く）                           |
| ログ                     | `~/Library/Logs` の直下                                                                                                                                               | すべて                                                                                             |
| 開発プロジェクト         | 選んだフォルダの下の `node_modules`、`target`、`.venv` など                                                                                                           | なし（「30日以上触っていないものを選択」ボタンあり）                                               |
| ダウンロード             | `~/Downloads` の直下                                                                                                                                                  | なし（「インストーラなどを選択」「90日以上前に追加したものを選択」ボタンあり）                     |
| アプリケーション         | `/Applications` と `~/Applications`（とその一段下のフォルダ）の `.app`                                                                                                | なし（「90日以上使っていないものを選択」ボタンあり）                                               |

概要の「見つかった不要ファイル」は、アプリケーション以外のカテゴリの合計です。入れてあるアプリは不要なファイルとは限らないので、アプリケーションのサイズはそのカードにだけ出します。

プロジェクトは、「開発プロジェクト」で選んだフォルダの下を探します。最初は何も選んでいないので、初めて開いたときに選びます。あとから追加や削除もできます。ホームフォルダ全体（とその上）、`~/Library` の中、アプリケーションのフォルダは選べません。選んだフォルダは `~/Library/Application Support/com.thundermiracle.osouji/settings.json` に保存します。`node_modules` は隣に `package.json` が、`target` は隣に `Cargo.toml` か `pom.xml` があるときだけ数えます。ほかの名前と目印のファイルは `src-tauri/src/domain/artifact_rule.rs` に、開発ツールのキャッシュの場所は `src-tauri/src/domain/dev_cache_rule.rs` にあります。

ダウンロードは macOS の許可が要るので、カテゴリを開いて「スキャンする」を押したときに初めてスキャンします。一度スキャンできれば、次からは起動したときにスキャンします。拒否したときは「システム設定を開く」から許可できます。日付は Finder の「追加日」で比べるので、昨日 zip から展開したフォルダは、中のファイルが古くても新しいものとして扱います。

アプリケーションは、アプリ本体と、`~/Library` に残る関連ファイルをまとめてゴミ箱に入れるアンインストールです。関連ファイルは、バンドル ID と完全に一致する名前（`Caches/<ID>`、`Preferences/<ID>.plist`、`Saved Application State/<ID>.savedState` など）と、アプリ名と完全に一致する `Application Support/<名前>`・`Logs/<名前>` だけで、場所の一覧は `src-tauri/src/domain/app_leftovers.rs` にあります。確認ダイアログで消すパスをすべて表示し、「関連ファイルも一緒に削除する」を外せばアプリだけを消します。次のアプリは選べません。

- 起動中のアプリ
- Apple のアプリ
- この Mac の別のアカウントが入れたアプリ

root が持つアプリ（App Store やインストーラで入れたもの）と、この Mac にないアカウントが持つアプリ（前の Mac から移したときの名残など）は、選ぶと Finder がゴミ箱に入れます。動かすのに管理者のパスワードが要るので、そのときに Finder が求めます。いくつ選んでも、まとめて1回です。Osouji が Finder を操作するので、初めてのときは macOS が許可を求めます（アドホック署名のため、ビルドし直すとまた求めます）。拒否したときは、システム設定の「プライバシーとセキュリティ」→「オートメーション」で許可できます。Finder を通すので、ゴミ箱の「戻す」も使えます。

`~/Library/Containers` などの中は macOS の許可が要るので、今は探していません。アプリはいつもゴミ箱に入れ、完全には削除しません。

Docker は、ビルドキャッシュと、どのコンテナ（止まっているものも含む）も使っていないイメージを `docker` コマンドで調べ、`docker builder prune --all --force` と `docker image rm` で消します。ファイルではないのでゴミ箱には入らず、いつも完全に削除します。イメージのサイズにはほかのイメージと共有する部分も含むため、実際に空くのはそれより少ないことがあります。Docker Desktop が起動していないときはスキャンできません。

アプリとツールの残りものは、次の3つです。

- Homebrew の古いバージョン。`brew cleanup --dry-run` で調べ、`brew cleanup` で消すので、ゴミ箱には入らず完全に削除します。最近のダウンロードは残るので、「開発ツールのキャッシュ」の Homebrew とは重なりません。
- Kiro CLI の自動更新が一時フォルダ（`getconf DARWIN_USER_TEMP_DIR`）に残す `kiro-cli-download*` フォルダ。中のディスクイメージがマウントされたままなので、`hdiutil detach` で取り外してから消します。取り外せないときは何も消しません（マウントされたままでは消しても空きません）。同じ場所の `kiro-log` などは使用中なので対象外です。
- Chrome（Beta・Dev・Canary も）の AI 機能のモデル `OptGuideOnDeviceModel`。その Chrome を終了しているときだけ消せます。`chrome://flags` の「Optimization Guide On Device Model」を Disabled にしないとまたダウンロードされるので、最初は選択していません。

標準ではゴミ箱に入れます。ゴミ箱は `NSFileManager` で使うため Finder の「戻す」は出ませんが、ゴミ箱から元の場所へドラッグすれば戻せます。確認のうえで完全に削除することもできます。

## 安全のための仕組み

- 画面から Rust 側へはパスではなく ID だけを送ります。Rust 側は直前のスキャンで見つけた ID しか受け付けません。
- 消す直前にもう一度確かめます。
  - そのカテゴリの場所の中にあること。パスは要素ごとに比べ、`..` を含むパスや、`~/Library/Caches` のような場所そのものは拒否します。
  - `~/Documents` や `~/Library/Application Support` などを含まないこと。
  - スキャンしたときの条件をまだ満たしていること。キャッシュなら `~/Library/Caches` の直下、開発ツールのキャッシュなら決まった場所そのもの（`~/.cargo/registry` は消しても `~/.cargo/bin` は消さない）、プロジェクトなら目印のファイルが隣にあることです。
  - アプリなら、スキャンしたときと同じバンドル ID で、自分か root か、この Mac にないアカウントのもので、起動していないこと。関連ファイルは、そのとき読んだ Info.plist から決め直し、ダイアログに出したものだけを消します。アプリを消せなかったときは関連ファイルも消しません。
  - Kiro CLI の残りなら一時フォルダの直下の `kiro-cli-download` で始まるフォルダで、中のイメージだけを取り外したこと。Chrome の AI モデルなら、その Chrome が起動していないこと。
  - Docker のイメージなら、まだあって、どのコンテナも使っていないこと。今付いているすべての名前で `docker image rm` し、`-f` は付けないので、使われているイメージは Docker 自身も消しません。コンテナの一覧を読めないときは、イメージを選べないようにします。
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

`OSOUJI_HOME` を設定すると、ホームフォルダの代わりにそのフォルダを探します（アプリもその中の `Applications` だけから探し、本物の `/Applications` は見ません）。設定もその中の `Library/Application Support/com.thundermiracle.osouji/settings.json` に保存するので、本物の設定は読みも変えもしません。`OSOUJI_APPLICATION_ROOTS`（`:` 区切り）は、アプリを探す場所を変えます。どれかが設定されている間は、サイドバーに「テスト用フォルダを使用中」と表示し、本物の Docker と Homebrew には触れません（見つからないものとして扱います）。`OSOUJI_HOME` の中の `tmp` が一時フォルダの代わりです。

```sh
scripts/make-fixture.sh /tmp/osouji-fixture
OSOUJI_HOME=/tmp/osouji-fixture pnpm tauri:dev
```

`scripts/make-fixture.sh` は、プロジェクトのフォルダとしてその中の `Code` を選んだ設定も書きます。最初に選ぶところから試すときは、その `settings.json` を消してください。

### 実際のホームフォルダを読むだけのテスト

何も消さずに、このMacで見つかるものとかかった時間を表示します。

```sh
cargo test --manifest-path src-tauri/Cargo.toml --release -- --ignored --nocapture scans_this_mac
```

## ビルド

```sh
pnpm tauri:build              # この Mac の CPU 用: src-tauri/target/release/bundle/macos/Osouji.app
pnpm run package:macos:dmg    # Apple シリコンと Intel の両方で動く DMG と、その SHA-256 を書いた dist/macos/dmg-manifest.json
```

DMG は `src-tauri/target/universal-apple-darwin/release/bundle/dmg` にできます。作るには、両方の CPU 向けの Rust を `rustup target add aarch64-apple-darwin x86_64-apple-darwin` で入れておきます。DMG の見た目を整える AppleScript が Finder を操作するので、ターミナルに Finder の操作の許可を求められることがあります。`CI=true` を付けて実行すると、その手順を省きます。

アドホック署名のため、ビルドし直すと macOS が別のアプリとみなし、フォルダへのアクセス許可を求め直すことがあります。

## リリース

main に push すると、Release Please が Conventional Commits（`feat:`・`fix:` など）を読み、バージョンと CHANGELOG.md を更新するプルリクエストを作ります。それをマージすると GitHub のリリースができ、Apple シリコンと Intel の両方で動く DMG がビルドされて添付されます（`.github/workflows/release-please.yml` と `macos-dmg.yml`）。リリースせずに DMG だけ欲しいときは、Actions の「macOS DMG Packaging」を手で実行すると、成果物として受け取れます。

GitHub Actions の CI は画面側（Biome・tsc・Vitest・ビルド）だけを確かめます。Rust 側は macOS でしかビルドできず、private リポジトリでは macOS のランナーが10倍の時間として数えられるためです。push する前に `pnpm run ci` を通してください。

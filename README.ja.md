# Rust Motion Icons

[English](README.md) · [한국어](README.ko.md) · **日本語**

[日本語のアイコンカタログを開く](https://mooyeon.com/rust-motion-icons/?lang=ja) · [Leptos のサンプルを開く](https://mooyeon.com/rust-motion-icons/leptos/)

Rust Motion Icons は、Web アプリで使えるアニメーション SVG アイコンを 334 種類収録しています。SVG をそのままコピーして使うほか、Rust 製の CLI や MCP で色や再生時間を指定して生成できます。動物のアイコンは 12 種類あり、猫はしっぽを振り、クジラは潮を吹きます。[SVG 一覧](references/) · [アイコンの出典（韓国語）](docs/ICON_REFERENCES.md)

ボールが着地でつぶれて弾み、ドミノが順に倒れ、プリズムを通った光が三色に分かれます。[モーショングラフィックス全26種類を見る](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EB%AA%A8%EC%85%98%EA%B7%B8%EB%9E%98%ED%94%BD)

16:9 の画面に合わせて描いたワイドアニメーションを6本収録しています。カタログで再生時間を調整し、フル HD（1920 × 1080）または 4K UHD（3840 × 2160）で書き出せます。各作品には小型のアイコン版もあります。[ワイド作品を再生する](https://mooyeon.com/rust-motion-icons/?lang=ja#format=wide) · [フル HD のオーロラ SVG を開く](https://mooyeon.com/rust-motion-icons/widescreen/aurora-ribbons.svg)

植物 12 種、天気 6 種、日用品 6 種をカテゴリ別に見ることができます。[植物](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%8B%9D%EB%AC%BC) · [天気](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EB%82%A0%EC%94%A8) · [日用品](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%83%9D%ED%99%9C%EC%9A%A9%ED%92%88)

建物12種類と学用品12種類には、それぞれの形に合わせた動きがあります。風車は四枚の羽根が回り、安全はさみは丸い刃先が開いたり閉じたりします。[建物](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EA%B1%B4%EB%AC%BC) · [学用品](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%ED%95%99%EC%9A%A9%ED%92%88)

交通案内、レシピの調理手順、運動記録に使えるアイコンも各8種類あります。[乗り物](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EA%B5%90%ED%86%B5%EC%88%98%EB%8B%A8) · [料理](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%9A%94%EB%A6%AC) · [スポーツ](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%8A%A4%ED%8F%AC%EC%B8%A0)

音楽の授業で扱う楽器、キャンプの道具や風景、天体観測や宇宙探査のアイコンを各8種類収録しています。[楽器](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%95%85%EA%B8%B0) · [キャンプ](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%BA%A0%ED%95%91) · [宇宙・天文](https://mooyeon.com/rust-motion-icons/?lang=ja#category=%EC%9A%B0%EC%A3%BC%C2%B7%EC%B2%9C%EB%AC%B8)

## CLI をインストールする

安定版の Rust と Git を用意し、次のコマンドで `main` ブランチからインストールします。`main` には 334 種類のプリセットと MCP サーバーが含まれます。v0.1.0 でリリースしたプリセットは 6 種類です。[v0.1.0 リリース](https://github.com/mooyeon-choi/rust-motion-icons/releases/tag/v0.1.0)

```sh
git clone --branch main https://github.com/mooyeon-choi/rust-motion-icons.git
cd rust-motion-icons
cargo install --locked --path .
```

## アイコンを探して生成する

インストール後は任意のディレクトリで実行できます。プリセット ID は英語です。CLI の `--category` には `list` に表示される韓国語の分類名を指定します。たとえば `동물` は「動物」です。

```sh
rust-motion-icons list
rust-motion-icons list --query search
rust-motion-icons list --category 동물
rust-motion-icons generate cat --color '#6C408A' --duration-ms 1000 --out public/icons/cat.svg
rust-motion-icons preview --out preview.html
```

この例では、しっぽを 1 秒周期で振る紫色の猫の SVG を `public/icons/cat.svg` に保存します。`--color` は `#RRGGBB`、`--duration-ms` は 100～10,000 ミリ秒の整数で指定します。省略するとプリセットの既定値を使います。CLI は出力先のディレクトリも作成します。

生成した `preview.html` をブラウザで開くと、オフラインでもカタログを使えます。初めて開くと英語で表示されます。言語メニューで **日本語** または **한국어** を選べます。英語の ID のほか、3 言語のアイコン名でも検索できます。カードを選ぶと 16・24・32 px のアニメーションと静止画を比較し、**SVG をダウンロード** で保存できます。[オフラインカタログ](docs/preview.html)

### ロゴや大きな画像に使う

カタログでアイコンのサイズを選ぶと、そのサイズでプレビューして SVG を保存できます。正方形は一辺が 24、64、192、512、1024 px、ヘッダー用の横長ロゴは 160 × 48 px と 320 × 96 px です。図形は縦横比を保ったまま中央に収まり、正方形のマークを横長に書き出すと左右が透明になります。

```sh
rust-motion-icons generate prism-split --size 512 --duration-ms 800 --out public/icons/prism.svg
rust-motion-icons generate prism-split --size 320x96 --duration-ms 800 --out public/icons/prism-logo.svg
```

CLI では正方形なら正の整数を一つ、長方形なら `2048x1152` のように `幅x高さ` を指定します。省略時のプリセットは 24 × 24 px です。[Leptos サンプルで 800 ミリ秒周期のプリズムのサイズを変える](https://mooyeon.com/rust-motion-icons/leptos/)

### 小さいアイコンと大きなイラストを使い分ける

全334種に小さいサイズ向けの図柄があります。プリズム、風車、ヒマワリ、クジラなど18種には、大きな画像向けに細部を描き込んだ図柄もあります。カタログでは同じサイズで両方を見比べ、アニメーションの再生時間を指定して SVG を保存できます。[詳細版の18種を見る](https://mooyeon.com/rust-motion-icons/?lang=ja#detail=detailed) · [512 px の SVG ファイル](references/detailed/)

```sh
rust-motion-icons list --detail detailed
rust-motion-icons list --wide
rust-motion-icons generate aurora-ribbons --size 3840x2160 --duration-ms 3200 --out aurora-4k.svg
rust-motion-icons generate prism-split --detail compact --size 48 --duration-ms 800 --out prism-small.svg
rust-motion-icons generate prism-split --detail detailed --size 512 --duration-ms 1200 --out prism-large.svg
```

既定の `--detail auto` は出力の短辺が 96 px 以上で、そのアイコンに詳細版がある場合に詳細版を選びます。たとえばプリズムは 160 × 48 px のロゴなら小型版、320 × 96 px なら詳細版になります。図柄は SVG の書き出し時に決まります。画面のレイアウトに合わせて図柄を切り替える場合は、書き出した2つのファイルを使い分けてください。

| 状態を表すプリセット | 既定の動き | 既定色 |
| --- | --- | --- |
| ![](references/loader.svg) `loader` | ローディングの円弧が 900 ミリ秒で 1 周する | `#315EBD` |
| ![](references/check.svg) `check` | 480 ミリ秒でチェックマークが現れる | `#167D52` |
| ![](references/error.svg) `error` | 感嘆符を一度強調する | `#B23C40` |
| ![](references/sync.svg) `sync` | 同期を表す 2 本の矢印が回転する | `#0E766F` |
| ![](references/upload.svg) `upload` | 矢印がトレイから上に動く | `#7353A6` |
| ![](references/download.svg) `download` | 矢印がトレイに向かって下に動く | `#196796` |

## Web アプリに表示する

`public/` をサイトのルートとして配信する場合は、先ほどの猫を次のように表示できます。OS で視差効果やアニメーションの抑制を設定している場合、ブラウザは同じ SVG の静止画を表示します。アイコンの意味を隣のテキストでも伝えている場合は `alt=""` を使います。

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="/icons/cat.svg?still#still">
  <img src="/icons/cat.svg" width="24" height="24" alt="猫">
</picture>
```

## MCP で自分の SVG に動きを付ける

Codex などの MCP クライアントに接続すると、たとえば「`tests/fixtures/figma-icon.svg` が 800 ミリ秒周期で脈動する SVG を作って」と依頼できます。Figma のレイヤーを指定する場合は、選択範囲へのリンクと読み取り権限のあるトークンを使います。[MCP の設定と使用例](docs/MCP.ja.md)

どのプリセットでも `get_icon_motion` で元のキーフレームを読み、`edit_icon_motion` で編集できます。たとえば「体は動かさず、猫のしっぽを800ミリ秒で2回振って」と依頼できます。[動きの編集例](docs/MCP.ja.md#プリセットの動きを編集する)

## Leptos のサンプルを実行する

リポジトリのルートで実行します。

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk --version 0.22.2
cd examples/leptos-save
trunk serve --locked --open
```

メモを入力して **저장**（保存）を押すと、約 1.2 秒間ローディングの円弧が回ります。ブラウザの `localStorage` にメモを書き込むとチェックマークに切り替わり、再読み込み後もメモが残ります。保存に失敗するとエラーアイコンが現れ、もう一度保存できます。

入力欄の上では、脈動するアイコンとプリズムの分光がそれぞれ800ミリ秒周期で再生されます。プリズムからは3本の光が順番に伸びます。ページ上部の **아이콘 카탈로그**（アイコンカタログ）から全プリセットを確認できます。[Leptos のソース](examples/leptos-save/src/main.rs)

## テストを実行する

Rust、Trunk、WebAssembly ターゲットに加え、ブラウザのテストには Node.js 20 以上と Python 3 が必要です。リポジトリのルートで実行します。

```sh
cargo test --locked
cargo build --locked
python3 scripts/reference_assets.py target/debug/rust-motion-icons --check
(cd examples/leptos-save && trunk build --release --locked)
cd tests/browser
npm ci
npx playwright install chromium firefox webkit
npm test
```

プリセットを変更した場合は、`--check` を外して同じ Python スクリプトを実行すると、SVG とカタログを更新できます。

モーショングラフィックスの性能だけを測るには、`tests/browser` で `npx playwright test kinetic-performance.spec.js --project=chromium` を実行します。24px の SVG を24個同時に表示し、既存の図柄と新しい図柄を交互に5回ずつ測定します。60Hz 環境での目標は、フレーム間隔の95パーセンタイルが20ms以下となることです。

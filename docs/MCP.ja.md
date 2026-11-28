# MCP でアニメーション SVG を作る

[English](MCP.md) · [한국어](MCP.ko.md) · **日本語** · [日本語 README](../README.ja.md)

プリセットの色や速さを変えたり、自分の SVG や Figma のレイヤーに動きを付けたりできます。MCP サーバーは標準入出力（stdio）を通して SVG のマークアップを返します。ファイルに保存する場合は、書き込み権限を持つクライアントに保存先を伝えます。

## Codex に接続する

日本語 README の手順で `main` から CLI をインストールします。ターミナルで `command -v rust-motion-icons` を実行し、実行ファイルの絶対パスを確認します。[CLI のインストール](../README.ja.md#cli-をインストールする)

`~/.codex/config.toml` に次の設定を追加し、`command` を確認したパスに置き換えます。`env_vars` は Figma のリンクを使う場合に指定します。プリセットとローカルの SVG だけを使う場合は、この行を省略できます。

```toml
[mcp_servers.rust-motion-icons]
command = "/absolute/path/to/rust-motion-icons"
args = ["mcp"]
env_vars = ["FIGMA_ACCESS_TOKEN"]
```

新しい Codex セッションを開き、「rust-motion-icons で `shopping-cart` を探して」と依頼します。`list_presets` は英語のプリセット ID、韓国語の表示名や用途を検索できます。`category` には韓国語の分類名を指定します。[Codex の MCP 設定](https://developers.openai.com/codex/mcp/)

## クライアントから依頼する

| ツール | 依頼の例 |
| --- | --- |
| `list_presets` | 「動物の分類 `동물` にあるアイコンと、それぞれの再生時間を一覧にして」 |
| `generate_icon` | 「`cat` を `#6C408A` にして、しっぽを 1 秒周期で振る SVG を `public/icons/cat.svg` に保存して」 |
| `animate_svg` | 「`tests/fixtures/figma-icon.svg` を読み込んで、800 ミリ秒周期で脈動する SVG を `public/icons/pulse.svg` に保存して」 |
| `animate_figma_node` | 「この Figma リンクで選択したレイヤーが 700 ミリ秒かけて一度上に動く SVG を作って」と依頼し、選択範囲へのリンクを添えます。 |

| 元の SVG | 800 ミリ秒周期の `pulse` |
| --- | --- |
| ![元の図形](../tests/fixtures/figma-icon.svg) | ![脈動する図形](figma-pulse.svg) |

`animate_svg` の `svg` には `<svg>` を含むマークアップを渡します。`animate_figma_node` の `url` には Figma の選択範囲へのリンクを渡します。どちらも `motion` で図形全体の動きを選び、`duration_ms` で再生時間を 100～10,000 ミリ秒の整数で指定できます。

| `motion` | 既定の再生時間 | 動き |
| --- | ---: | --- |
| `spin` | 1,200 ミリ秒 | 回転を繰り返す |
| `pulse` | 1,000 ミリ秒 | 拡大と縮小を繰り返す |
| `rise` | 540 ミリ秒 | 一度上に動き、元の位置で止まる |
| `fall` | 540 ミリ秒 | 一度下に動き、元の位置で止まる |

## Figma のレイヤーを読み込む

1. Figma で対象のレイヤーまたはフレームを選択し、**Copy link to selection** でリンクをコピーします。たとえば `https://www.figma.com/design/AbCdEf123/Icons?node-id=12-34` のように、リンクに `node-id` が含まれます。
2. ファイルを開ける Figma アカウントで、`file_content:read` 権限を持つ個人アクセストークンを発行します。Codex を起動するプロセスの環境変数 `FIGMA_ACCESS_TOKEN` に値を設定し、新しいセッションを開きます。上の設定ファイルには変数名だけを記述します。[Figma の認証](https://developers.figma.com/docs/rest-api/authentication/) · [権限の一覧](https://developers.figma.com/docs/rest-api/scopes/)
3. リンクと希望する動きをクライアントに伝えます。サーバーは指定したレイヤーを SVG として書き出し、動きを付けます。Figma 内のテキストは書き出し時にアウトラインに変換します。[Figma の書き出し API](https://developers.figma.com/docs/rest-api/file-endpoints/)

読み込める SVG の上限は 1 MiB です。ベクター図形、グループ、変形、グラデーション、SVG 内のクリップとマスクを使えます。画像を含むデザインではベクター部分を選んでください。自分で書き出した SVG にテキストが含まれる場合は、事前にアウトラインに変換します。

## Web アプリで再生する

生成した `pulse.svg` を `/icons/` に配置します。端末でアニメーションの抑制を設定している場合は、次の `<picture>` が静止画を選びます。`?still` は静止画のキャッシュを区別し、`#still` は SVG の静止状態を指定します。隣に同じ意味のテキストがある場合は、例のように `alt=""` とします。

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="/icons/pulse.svg?still#still">
  <img src="/icons/pulse.svg" width="32" height="24" alt="">
</picture>
```

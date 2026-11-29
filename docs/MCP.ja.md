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

## SVG のサイズを指定する

`generate_icon`、`edit_icon_motion`、`animate_svg`、`animate_figma_node` に任意の文字列 `size` を渡せます。512 × 512 px の正方形には `"512"`、ヘッダー用の横長ロゴには `"320x96"` を指定します。図形は縦横比を保ったままキャンバスの中央に収まります。省略するとプリセットや読み込んだ SVG の元のサイズを使います。

320 × 96 px のロゴでプリズムの光を 800 ミリ秒周期で分光させるには、次の引数で `edit_icon_motion` を呼び出します。

```json
{"preset":"prism-split","detail":"detailed","duration_ms":800,"size":"320x96"}
```

`list_presets` に `{"detail":"detailed"}` を渡すと、両方の図柄があるアイコンを探せます。組み込みアイコンの `detail` は `compact`、`detailed`、`auto` から選びます。自動では出力の短辺が 96 px 以上で詳細版があれば、その図柄を使います。詳細版の動きを編集するには、`get_icon_motion` で `detail` を指定し、返された設定を `edit_icon_motion` に渡してください。取り込んだ SVG と Figma レイヤーには元の図柄を使います。

ワイド作品は `list_presets` に `{"wide":true}` を渡すと見つかります。`generate_icon` に `{"preset":"aurora-ribbons","size":"3840x2160","duration_ms":3200}` を渡すと、3.2秒周期の 4K SVG を書き出せます。

## プリセットの動きを編集する

MCP クライアントに「猫のしっぽの動きを読み取り、体はそのままで、800ミリ秒の間にしっぽを2回振るようにして。`cat.svg` に保存して」と依頼できます。

1. `get_icon_motion` に `{"preset":"cat"}` を渡すと、ID、再生時間、再生方法、方向、イージング、回転中心、元のキーフレームが返ります。
2. 構造化された結果を `edit_icon_motion` に渡し、変更したい項目を編集します。速さだけを変える場合は `{"preset":"cat","duration_ms":800}` だけで、元の回転中心とキーフレームを使えます。
3. 返された SVG を保存します。あとで同じ動きを調整するには、呼び出しに使った JSON も保存してください。編集は毎回、指定したプリセットから始まります。

`edit_icon_motion` に `{"preset":"domino-wave","duration_ms":800}` を渡すと、ドミノが素早く倒れます。各ドミノが倒れ始める間隔も再生時間に合わせて短くなります。

以下の引数で `edit_icon_motion` を呼び出すと、しっぽが2回動き、周期の最後の20%は静止します。[元の猫](https://github.com/mooyeon-choi/rust-motion-icons/blob/main/references/cat.svg) · [編集後の SVG](cat-tail-flick.svg)

```json
{
  "preset": "cat",
  "duration_ms": 800,
  "keyframes": [
    {"at": 0,   "transform": "rotate(0deg)"},
    {"at": 20,  "transform": "rotate(-24deg)"},
    {"at": 40,  "transform": "rotate(0deg)"},
    {"at": 60,  "transform": "rotate(-24deg)"},
    {"at": 80,  "transform": "rotate(0deg)"},
    {"at": 100, "transform": "rotate(0deg)"}
  ]
}
```

`at` は1周期の進行率（%）です。キーフレームは1〜32個を昇順に指定し、各フレームに `transform`、`opacity`（0〜1）、または両方を入れます。`keyframes` を渡すと配列全体が置き換わります。1か所だけ変えるには元の配列をコピーし、その項目を編集してください。開始点や終了点を省略すると、静止時の値が使われます。

- **変形**には `translate`、`translateX/Y`（px または %）、`rotate`、`skewX/Y`（deg）、`scale`、`scaleX/Y`（倍率）を適用順に指定するか、`none` を使います。1フレームに指定できる変形は最大8個です。移動量は±96pxまたは±400%、角度は±3,600度、倍率は±16の範囲で指定します。`origin` は各軸を0〜24に正規化した `[x,y]` 座標で、`[12,12]` が中央です。
- **タイミング**は `duration_ms`（100〜10,000）と `easing`（`linear`、`ease`、`ease-in`、`ease-out`、`ease-in-out`）で決まります。
- **再生方法**は `playback` に `loop` または `once` を指定します。1回再生すると最後の姿勢で止まります。`direction` は `normal`、`reverse`、`alternate`、`alternate-reverse` から選べます。視差効果を減らす設定では元の静止画を表示します。

`animate_svg` と `animate_figma_node` にも、元の素材と基本の `motion` に加えて同じ編集項目を渡せます。読み込んだ図形は全体が一緒に動きます。たとえば `"motion":"pulse"`、`"duration_ms":800`、`"playback":"once"` で1回だけ脈動します。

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

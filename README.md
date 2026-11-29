# Rust Motion Icons

**English** · [한국어](README.ko.md) · [日本語](README.ja.md)

[Open the live icon catalog](https://mooyeon.com/rust-motion-icons/?lang=en) · [Run the live Leptos example](https://mooyeon.com/rust-motion-icons/leptos/)

Generate standalone animated SVGs for web apps with a Rust CLI or an MCP client. The catalog has **334 presets** on `main`, including hand-drawn animals, plants, buildings and school supplies. If a preset already looks right, copy its SVG straight into your app. [Browse the SVG files](references/) · [Animal previews and icon sources (한국어)](docs/ICON_REFERENCES.md#동물-아이콘)

A ball squashes on impact, dominoes tip in sequence, and a prism splits light into three rays. [Preview all 26 motion graphics](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EB%AA%A8%EC%85%98%EA%B7%B8%EB%9E%98%ED%94%BD)

Six widescreen animations are drawn for a 16:9 frame. Open a scene to change its loop duration and export it at Full HD (1920 × 1080) or 4K UHD (3840 × 2160). Each also has a compact icon for controls. [Play the widescreen collection](https://mooyeon.com/rust-motion-icons/?lang=en#format=wide) · [Open the Full HD aurora SVG](https://mooyeon.com/rust-motion-icons/widescreen/aurora-ribbons.svg)

Explore 12 plants, 6 weather icons and 6 everyday objects. [Plants](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%8B%9D%EB%AC%BC) · [Weather](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EB%82%A0%EC%94%A8) · [Everyday objects](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%83%9D%ED%99%9C%EC%9A%A9%ED%92%88)

The 12 buildings and 12 school supplies each have their own motion. The windmill’s sails turn, and the safety scissors open and close. [Buildings](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EA%B1%B4%EB%AC%BC) · [School supplies](https://mooyeon.com/rust-motion-icons/?lang=en#category=%ED%95%99%EC%9A%A9%ED%92%88)

Browse eight animated icons each for transport maps, recipe steps and sports activities. [Transport](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EA%B5%90%ED%86%B5%EC%88%98%EB%8B%A8) · [Cooking](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%9A%94%EB%A6%AC) · [Sports](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%8A%A4%ED%8F%AC%EC%B8%A0)

Explore eight instruments for music lessons, eight campsite icons and eight subjects for astronomy activities. [Musical instruments](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%95%85%EA%B8%B0) · [Camping](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%BA%A0%ED%95%91) · [Space & astronomy](https://mooyeon.com/rust-motion-icons/?lang=en#category=%EC%9A%B0%EC%A3%BC%C2%B7%EC%B2%9C%EB%AC%B8)

## Install the CLI

Install Git and stable Rust with Cargo, then run these commands. The `main` branch includes the full catalog and the MCP server. The tagged [v0.1.0 release](https://github.com/mooyeon-choi/rust-motion-icons/releases/tag/v0.1.0) contains the original six presets.

```sh
git clone --branch main https://github.com/mooyeon-choi/rust-motion-icons.git
cd rust-motion-icons
cargo install --locked --path .
```

## Find, generate and preview an icon

```sh
rust-motion-icons list
rust-motion-icons list --query search
rust-motion-icons list --category 동물
rust-motion-icons generate cat --color '#6C408A' --duration-ms 1000 --out public/icons/cat.svg
rust-motion-icons preview --out preview.html
```

The example writes a purple cat that swishes its tail once per second. You can run the installed CLI from any directory. It creates missing output directories. Omit the color and duration to use the preset defaults, or pass a six-digit RGB color and a duration of 100 to 10,000 ms.

Open `preview.html` in a browser to use the catalog offline. It opens in English on your first visit. Use the language selector to switch to Korean or Japanese. Search by preset ID or by name in any of the three languages. The CLI accepts the Korean category names printed by `list`, such as `동물` (animals).

Select an icon to compare its animated and still frames at 16, 24 and 32 px. Choose a size to preview a larger version, then select **Download SVG** to save it at that size. [Offline catalog file](docs/preview.html)

### Size an icon for a logo or a large image

The catalog offers square canvases of 24, 64, 192, 512 and 1024 px, plus 160 × 48 and 320 × 96 px for a header logo. The artwork stays centered and keeps its proportions. A square mark on a wide canvas has transparent space on both sides.

```sh
rust-motion-icons generate prism-split --size 512 --duration-ms 800 --out public/icons/prism.svg
rust-motion-icons generate prism-split --size 320x96 --duration-ms 800 --out public/icons/prism-logo.svg
```

Use a positive integer for a square or `WIDTHxHEIGHT` for a custom canvas, such as `2048x1152`. Without `--size`, presets export at 24 × 24 px. Try the size selector on the 800 ms prism in the [live Leptos example](https://mooyeon.com/rust-motion-icons/leptos/).

### Choose compact or detailed artwork

All 334 presets have a compact drawing. Eighteen also have a hand-drawn version for large images, including the prism, windmill, sunflower and whale. In the catalog you can compare both drawings at the same size, set the animation duration and download that version. [Browse the 18 detailed icons](https://mooyeon.com/rust-motion-icons/?lang=en#detail=detailed) · [Copy the 512 px SVGs](references/detailed/)

```sh
rust-motion-icons list --detail detailed
rust-motion-icons list --wide
rust-motion-icons generate aurora-ribbons --size 3840x2160 --duration-ms 3200 --out aurora-4k.svg
rust-motion-icons generate prism-split --detail compact --size 48 --duration-ms 800 --out prism-small.svg
rust-motion-icons generate prism-split --detail detailed --size 512 --duration-ms 1200 --out prism-large.svg
```

The default `--detail auto` selects the detailed drawing when one exists and the shorter side of the export is at least 96 px. A 160 × 48 px logo gets the compact drawing and a 320 × 96 px logo gets the detailed one. The choice is saved in the SVG. Use the two exported files when your layout needs different artwork at different sizes.

| Status preset | Default animation | Color |
| --- | --- | --- |
| ![](references/loader.svg) `loader` | The arc turns once every 900 ms. | `#315EBD` |
| ![](references/check.svg) `check` | The check appears over 480 ms and stays visible. | `#167D52` |
| ![](references/error.svg) `error` | The exclamation mark pulses once over 480 ms. | `#B23C40` |
| ![](references/sync.svg) `sync` | Two arrows turn together every 1,200 ms. | `#0E766F` |
| ![](references/upload.svg) `upload` | The arrow rises from the tray over 540 ms. | `#7353A6` |
| ![](references/download.svg) `download` | The arrow drops toward the tray over 540 ms. | `#196796` |

## Use the SVG in a web app

If your app serves `public/` at the site root, this example displays the cat you generated. The browser selects its still pose when the user requests reduced motion. Use an empty `alt` when adjacent text already conveys the icon's meaning.

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="/icons/cat.svg?still#still">
  <img src="/icons/cat.svg" width="24" height="24" alt="Cat">
</picture>
```

## Create an icon with MCP

Connect a stdio MCP client to `rust-motion-icons mcp`. Try “Make a purple cat with a one-second tail swish” or “Read `tests/fixtures/figma-icon.svg` and make it pulse every 800 ms.” You can also paste a link to a selected Figma layer. Only the Figma link import needs a Figma access token. [MCP setup, tools and Figma import](docs/MCP.md)

Use `get_icon_motion` to read any preset’s original keyframes and `edit_icon_motion` to change them. For example, ask for two tail flicks in 800 ms while the cat’s body stays still. [Motion editing example](docs/MCP.md#edit-a-built-in-motion)

## Run the Leptos example

From the repository root, install the WebAssembly target and Trunk, then start the example.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk --version 0.22.2
cd examples/leptos-save
trunk serve --locked --open
```

Type a note and select **저장** (Save). A spinner appears for 1.2 seconds. A check appears when the browser saves the note to local storage. Reload to see the saved text. If storage fails, the example displays an error and lets you retry. Above the form, the pulse and prism previews each loop every 800 ms. In the prism, the three rays extend in sequence. Choose **아이콘 카탈로그** to open the catalog. [Leptos source](examples/leptos-save/src/main.rs)

## Run the checks

Start in the repository root after installing the WebAssembly target and Trunk. The browser tests also use Node.js 20 or later and Python 3.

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

The reference check compares the generated SVGs and catalog with the committed files. After editing a preset, run the same Python command without `--check` to regenerate them. The browser tests cover the offline catalog, the Leptos save flow and reduced motion. [Project plan (한국어)](docs/PROJECT_PLAN.md) · [CLI and browser test notes (한국어)](docs/STAGE_2.md)

To repeat the motion graphics benchmark alone, run `npx playwright test kinetic-performance.spec.js --project=chromium` from `tests/browser`. It displays 24 SVGs at 24px and alternates five samples each for the original and new designs. The 60 Hz target is a 95th-percentile frame interval of 20 ms or less.

# Create animated SVGs with MCP

**English** · [한국어](MCP.ko.md) · [日本語](MCP.ja.md) · [Project README](../README.md)

Use a built-in preset, your own SVG or a selected Figma layer. The local MCP server returns SVG markup. A client with file access can save that markup to a path you choose.

## Connect a client

[Install the CLI from the main branch](../README.md#install-the-cli), then find its absolute path.

```sh
command -v rust-motion-icons
```

In a client that supports stdio, use that path as the command and `mcp` as its only argument. For Codex, add this table to `~/.codex/config.toml`. Replace the example path with the output of the command above. The `env_vars` line is optional and only needed for Figma links.

```toml
[mcp_servers.rust-motion-icons]
command = "/absolute/path/to/rust-motion-icons"
args = ["mcp"]
env_vars = ["FIGMA_ACCESS_TOKEN"]
```

Start a new Codex session and ask it to find the `shopping-cart` icon using `rust-motion-icons`. [Codex MCP configuration](https://developers.openai.com/codex/mcp/)

## Choose an input

| Tool | What to ask your client |
| --- | --- |
| `list_presets` | “Show the animal presets in category `동물` with their default durations.” |
| `generate_icon` | “Make a purple `cat` icon in `#6C408A` with a 1,000 ms tail swish. Save it to `public/icons/cat.svg`.” |
| `animate_svg` | “Read `tests/fixtures/figma-icon.svg`, make it pulse every 800 ms, and save it to `public/icons/pulse.svg`.” |
| `animate_figma_node` | Paste a Figma selection link and ask “Make this layer rise once over 700 ms.” |

`list_presets` searches all 334 presets. Pass an English ID or a Korean label in `query`, or an exact Korean category name in `category`. For example, `{"category":"동물","query":"cat"}` finds the cat. For `generate_icon`, pass the ID in `preset`.

`animate_svg` takes the SVG markup in `svg`. `animate_figma_node` takes the selection link in `url`. Both animate the whole drawing and accept the following `motion` values. Override the default with `duration_ms` between 100 and 10,000.

| Motion | Playback | Default duration |
| --- | --- | ---: |
| `spin` | Rotate continuously | 1,200 ms |
| `pulse` | Pulse continuously | 1,000 ms |
| `rise` | Rise once and settle in the original position | 540 ms |
| `fall` | Fall once and settle in the original position | 540 ms |

| Source SVG | Result of an 800 ms pulse |
| --- | --- |
| ![Sample vector](../tests/fixtures/figma-icon.svg) | ![Pulsing sample vector](figma-pulse.svg) |

## Set the SVG size

`generate_icon`, `edit_icon_motion`, `animate_svg` and `animate_figma_node` accept an optional `size` string. Use `"512"` for a 512 × 512 px square or `"320x96"` for a header logo. The drawing keeps its proportions and sits in the center of the canvas. Omit `size` to keep the preset or imported artwork at its original size.

To make the prism split light every 800 ms on a 320 × 96 px canvas, call `edit_icon_motion` with:

```json
{"preset":"prism-split","detail":"detailed","duration_ms":800,"size":"320x96"}
```

Use `list_presets` with `{"detail":"detailed"}` to find presets with two drawings. For a built-in icon, `detail` accepts `compact`, `detailed` or `auto`. Auto uses the detailed drawing, when available, for canvases whose shorter side is at least 96 px. To edit a detailed drawing's motion, request that detail with `get_icon_motion` and pass the returned recipe to `edit_icon_motion`. Imported SVGs and Figma layers use the artwork you supply.

For a 16:9 scene, call `list_presets` with `{"wide":true}`. Pass `{"preset":"aurora-ribbons","size":"3840x2160","duration_ms":3200}` to `generate_icon` to export a 4K loop.

## Edit a built-in motion

Ask your MCP client, “Read the cat’s tail motion. Make it flick twice in 800 ms, keep the body still and save the result as `cat.svg`.”

1. Call `get_icon_motion` with `{"preset":"cat"}`. Its structured result contains the preset ID, duration, playback, direction, easing, pivot and original keyframes.
2. Pass the result to `edit_icon_motion` and change the fields you want. For a timing-only edit, `{"preset":"cat","duration_ms":800}` is enough. The tool keeps the original pivot and keyframes.
3. Save the returned SVG. To refine your version later, keep the arguments alongside it. Each call starts from the named built-in preset.

For a faster domino cascade, call `edit_icon_motion` with `{"preset":"domino-wave","duration_ms":800}`. The interval between tiles scales with the cycle.

The following `edit_icon_motion` arguments move the tail twice, then let it rest for the last fifth of the cycle. [Original cat](https://github.com/mooyeon-choi/rust-motion-icons/blob/main/references/cat.svg) · [Edited SVG](cat-tail-flick.svg)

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

Each `at` is a percentage of one cycle. Supply 1–32 frames in increasing order. A frame sets `transform`, `opacity` (0–1), or both. Sending `keyframes` replaces the whole array. To change one moment, copy the original array and edit that entry. Omitted endpoints use the artwork’s resting values.

- **Motion** supports ordered `translate`, `translateX/Y` (px or %), `rotate` and `skewX/Y` (deg), `scale` and `scaleX/Y` (unitless), or `none`. Use up to eight transforms per frame. The limits are ±96px or ±400% for translation, ±3,600° for angles and ±16 for scale. The `origin` is an `[x,y]` pair on a normalized 0–24 canvas. `[12,12]` is the center.
- **Timing** accepts `duration_ms` from 100 to 10,000, and `easing` of `linear`, `ease`, `ease-in`, `ease-out` or `ease-in-out`.
- **Playback** accepts `loop` or `once` (holds the final pose). Set `direction` to `normal`, `reverse`, `alternate` or `alternate-reverse`. Reduced motion shows the original still pose.

For `animate_svg` and `animate_figma_node`, pass the same optional motion fields alongside the source and base `motion`. They apply to the whole imported drawing. For example, pass `"motion":"pulse"`, `"duration_ms":800` and `"playback":"once"` to pulse once.

## Import a Figma layer

1. Select an icon layer or frame in Figma and choose **Copy link to selection**. The link must include the `node-id`, as in `https://www.figma.com/design/AbCdEf123/Icons?node-id=12-34`.
2. From a Figma account that can read the file, create a personal access token with the `file_content:read` scope. Set `FIGMA_ACCESS_TOKEN` in the environment that launches your MCP client. In the configuration above, only the variable name goes in the file. Restart the client so the server inherits it. [Figma authentication](https://developers.figma.com/docs/rest-api/authentication/) · [Figma scopes](https://developers.figma.com/docs/rest-api/scopes/)
3. Send the selection link and a motion to the client. The server requests an SVG export of that node with text converted to outlines, then animates the exported artwork. [Figma file endpoints](https://developers.figma.com/docs/rest-api/file-endpoints/)

For a local import, supply up to 1 MiB of vector SVG. Shapes, groups, transforms, gradients, internal clipping and masks are supported. If your design includes a bitmap, select the vector layers for export. Convert text to outlines before passing a local SVG to `animate_svg`.

## Display the result

Serve the saved file from your app. This example assumes `public/` is the site root. The `?still` query gives the still image its own cache entry, and `#still` selects the static drawing when the browser requests reduced motion.

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="/icons/pulse.svg?still#still">
  <img src="/icons/pulse.svg" width="32" height="24" alt="">
</picture>
```

Use an empty `alt` if nearby text describes the same state. Give the image a meaningful `alt` if it conveys that information on its own.

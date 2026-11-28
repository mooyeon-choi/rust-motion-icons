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

`list_presets` searches all 308 presets. Pass an English ID or a Korean label in `query`, or an exact Korean category name in `category`. For example, `{"category":"동물","query":"cat"}` finds the cat. For `generate_icon`, pass the ID in `preset`.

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

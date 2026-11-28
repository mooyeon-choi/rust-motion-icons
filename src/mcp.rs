use rmcp::{
    Json, ServerHandler, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{figma, icons::Preset, imported, parse_color};

#[derive(Serialize, JsonSchema)]
struct PresetInfo {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    playback: &'static str,
    duration_ms: u32,
    category: &'static str,
}

#[derive(Serialize, JsonSchema)]
struct Presets {
    presets: Vec<PresetInfo>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListPresets {
    /// Words from the English name, Korean label, meaning or category.
    query: Option<String>,
    /// Exact Korean category name, for example 상태.
    category: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct GenerateIcon {
    preset: Preset,
    /// Optional stroke color in #RRGGBB format.
    color: Option<String>,
    /// Duration of one cycle in milliseconds. Defaults to the preset duration.
    #[schemars(range(min = 100, max = 10000))]
    duration_ms: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnimateFigmaNode {
    /// Figma link copied from a selected design node, including its node-id.
    url: String,
    motion: imported::Motion,
    /// Duration of one cycle in milliseconds. Defaults to the chosen motion's duration.
    #[schemars(range(min = 100, max = 10000))]
    duration_ms: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnimateSvg {
    /// The source SVG markup, including the svg root element.
    svg: String,
    motion: imported::Motion,
    /// Duration of one cycle in milliseconds. Defaults to the chosen motion's duration.
    #[schemars(range(min = 100, max = 10000))]
    duration_ms: Option<u32>,
}

#[derive(Clone)]
struct IconServer;

#[tool_router]
impl IconServer {
    #[tool(
        description = "List built-in animated SVG presets with their category and playback settings. Filter using an English or Korean query or an exact category.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn list_presets(&self, Parameters(args): Parameters<ListPresets>) -> Json<Presets> {
        Json(Presets {
            presets: Preset::matching(args.query.as_deref(), args.category.as_deref())
                .map(|p| PresetInfo {
                    name: p.name(),
                    label: p.label(),
                    meaning: p.meaning(),
                    playback: p.playback(),
                    duration_ms: p.duration_ms(),
                    category: p.category(),
                })
                .collect(),
        })
    }

    #[tool(
        description = "Generate an animated SVG from a built-in preset. Returns standalone SVG markup.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn generate_icon(&self, Parameters(args): Parameters<GenerateIcon>) -> Result<String, String> {
        imported::validate_duration(args.duration_ms)?;
        let color = args.color.as_deref().map(parse_color).transpose()?;
        Ok(args.preset.render(color.as_deref(), args.duration_ms))
    }

    #[tool(
        description = "Animate the vector artwork in a selected Figma node. Supply a Figma URL containing node-id. The server reads FIGMA_ACCESS_TOKEN from its environment and returns standalone SVG markup.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn animate_figma_node(
        &self,
        Parameters(args): Parameters<AnimateFigmaNode>,
    ) -> Result<String, String> {
        imported::validate_duration(args.duration_ms)?;
        let svg = figma::fetch_svg(&args.url).await?;
        imported::animate_svg(&svg, args.motion, args.duration_ms)
    }

    #[tool(
        description = "Animate supplied SVG vector markup, such as an SVG exported from Figma. Returns standalone SVG markup. Works offline.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn animate_svg(&self, Parameters(args): Parameters<AnimateSvg>) -> Result<String, String> {
        imported::animate_svg(&args.svg, args.motion, args.duration_ms)
    }
}

#[tool_handler]
impl ServerHandler for IconServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")))
            .with_instructions("Use list_presets and generate_icon for built-in icons, animate_figma_node for a Figma selection, or animate_svg for exported vector markup. The client can save the returned SVG as a .svg file.")
    }
}

pub(crate) async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    IconServer
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}

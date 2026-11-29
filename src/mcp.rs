use rmcp::{
    Json, ServerHandler, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    canvas_size::CanvasSize,
    figma,
    icons::{Detail, Preset},
    imported,
    motion_edit::{self, MotionEdit},
    parse_color,
};

#[derive(Serialize, JsonSchema)]
struct PresetInfo {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    playback: &'static str,
    duration_ms: u32,
    category: &'static str,
    available_details: &'static [Detail],
    /// This preset has a native 16:9 detailed composition.
    wide: bool,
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
    /// Filter by available artwork. Use detailed to find the large-image variants.
    #[serde(default)]
    detail: Detail,
    /// Set to true to list only presets with a native 16:9 detailed composition.
    #[serde(default)]
    wide: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct GenerateIcon {
    preset: Preset,
    size: Option<CanvasSize>,
    #[serde(default)]
    detail: Detail,
    /// Optional stroke color in #RRGGBB format.
    color: Option<String>,
    /// Duration of one cycle in milliseconds. Defaults to the preset duration.
    #[schemars(range(min = 100, max = 10000))]
    duration_ms: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct GetIconMotion {
    preset: Preset,
    #[serde(default)]
    detail: Detail,
    size: Option<CanvasSize>,
}

#[derive(Serialize, JsonSchema)]
struct PresetMotion {
    preset: &'static str,
    detail: Detail,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<CanvasSize>,
    #[serde(flatten)]
    motion: MotionEdit,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EditIconMotion {
    preset: Preset,
    size: Option<CanvasSize>,
    #[serde(default)]
    detail: Detail,
    /// Optional stroke color in #RRGGBB format.
    color: Option<String>,
    #[serde(flatten)]
    motion: MotionEdit,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnimateFigmaNode {
    /// Figma link copied from a selected design node, including its node-id.
    url: String,
    motion: imported::Motion,
    size: Option<CanvasSize>,
    #[serde(flatten)]
    edits: MotionEdit,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnimateSvg {
    /// The source SVG markup, including the svg root element.
    svg: String,
    motion: imported::Motion,
    size: Option<CanvasSize>,
    #[serde(flatten)]
    edits: MotionEdit,
}

#[derive(Clone)]
struct IconServer;

#[tool_router]
impl IconServer {
    #[tool(
        description = "List built-in animated SVG presets with their category and playback settings. Filter by query, category, artwork detail, or wide=true for widescreen compositions.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn list_presets(&self, Parameters(args): Parameters<ListPresets>) -> Json<Presets> {
        Json(Presets {
            presets: Preset::matching(
                args.query.as_deref(),
                args.category.as_deref(),
                args.detail,
                args.wide,
            )
            .map(|p| PresetInfo {
                name: p.name(),
                label: p.label(),
                meaning: p.meaning(),
                playback: p.playback(),
                duration_ms: p.duration_ms(),
                category: p.category(),
                wide: p.has_wide_artwork(),
                available_details: if p.detailed().is_some() {
                    &[Detail::Compact, Detail::Detailed]
                } else {
                    &[Detail::Compact]
                },
            })
            .collect(),
        })
    }

    #[tool(
        description = "Generate an animated SVG from a built-in preset. Returns standalone SVG markup.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn generate_icon(&self, Parameters(args): Parameters<GenerateIcon>) -> Result<String, String> {
        motion_edit::validate_duration(args.duration_ms)?;
        let color = args.color.as_deref().map(parse_color).transpose()?;
        let drawing = args.preset.select_detail(args.detail, args.size)?;
        Ok(drawing.render(color.as_deref(), args.duration_ms, args.size))
    }

    #[tool(
        description = "Read a built-in icon's original motion as editable parameters. Pass the structured result directly to edit_icon_motion. Change individual keys in the returned keyframes array to refine a gesture.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn get_icon_motion(
        &self,
        Parameters(args): Parameters<GetIconMotion>,
    ) -> Result<Json<PresetMotion>, String> {
        let drawing = args.preset.select_detail(args.detail, args.size)?;
        Ok(Json(PresetMotion {
            preset: drawing.name(),
            motion: drawing.motion_recipe(),
            detail: args.detail,
            size: args.size,
        }))
    }

    #[tool(
        description = "Edit the moving part of a built-in icon and return a standalone SVG. Omitted settings retain the preset defaults. Supplying keyframes replaces the timeline. For another revision, reuse your edited arguments.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn edit_icon_motion(
        &self,
        Parameters(args): Parameters<EditIconMotion>,
    ) -> Result<String, String> {
        let color = args.color.as_deref().map(parse_color).transpose()?;
        let drawing = args.preset.select_detail(args.detail, args.size)?;
        let mut motion = drawing.motion_recipe();
        motion.override_with(args.motion)?;
        Ok(drawing.render_edited(color.as_deref(), &motion, args.size))
    }

    #[tool(
        description = "Animate a selected Figma node and return standalone SVG markup. Supply a selection URL and base motion, optionally with custom keyframes or timing. Reads FIGMA_ACCESS_TOKEN from the server environment.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn animate_figma_node(
        &self,
        Parameters(args): Parameters<AnimateFigmaNode>,
    ) -> Result<String, String> {
        args.edits.validate()?;
        let svg = figma::fetch_svg(&args.url).await?;
        imported::animate_svg(&svg, args.motion, args.edits, args.size)
    }

    #[tool(
        description = "Animate supplied SVG vector markup offline and return standalone SVG markup. Choose a base motion and optionally edit its keyframes, origin or timing. The motion applies to the whole drawing.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn animate_svg(&self, Parameters(args): Parameters<AnimateSvg>) -> Result<String, String> {
        imported::animate_svg(&args.svg, args.motion, args.edits, args.size)
    }
}

#[tool_handler]
impl ServerHandler for IconServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")))
            .with_instructions("Find built-in icons with list_presets. Use generate_icon for the original motion, or get_icon_motion followed by edit_icon_motion to customize it. Use animate_figma_node for a Figma selection or animate_svg for other vector artwork. Save the returned SVG in the client.")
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

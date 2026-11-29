use base64::{Engine, engine::general_purpose::STANDARD};
use roxmltree::{Document, Node, ParsingOptions};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    canvas_size::CanvasSize,
    motion_edit::{Easing, MotionEdit, Playback},
};

const SVG: &str = "http://www.w3.org/2000/svg";
const XLINK: &str = "http://www.w3.org/1999/xlink";

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Motion {
    Spin,
    Pulse,
    Rise,
    Fall,
}

fn local_id(value: &str) -> bool {
    value.strip_prefix('#').is_some_and(|id| {
        !id.is_empty()
            && id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b':'))
    })
}

fn unit_channel(value: &str) -> bool {
    let value = value.trim();
    let (number, max) = value.strip_suffix('%').map_or((value, 1.0), |n| (n, 100.0));
    number
        .parse::<f64>()
        .is_ok_and(|n| (0.0..=max).contains(&n))
}

fn profile_color(args: &str) -> bool {
    let (channels, alpha) = args.split_once('/').unwrap_or((args, "1"));
    let mut fields = channels.split_ascii_whitespace();
    matches!(fields.next(), Some("display-p3" | "srgb"))
        && (0..3).all(|_| fields.next().is_some_and(unit_channel))
        && fields.next().is_none()
        && unit_channel(alpha)
}

fn safe_paint(value: &str) -> bool {
    let value = value.trim();
    if let Some(id) = value.strip_prefix("url(").and_then(|v| v.strip_suffix(')')) {
        return local_id(id.trim());
    }
    if let Some((function, args)) = value.split_once('(') {
        let Some(args) = args.strip_suffix(')') else {
            return false;
        };
        return match function {
            "color" => profile_color(args),
            "rgb" | "rgba" | "hsl" | "hsla" => args
                .bytes()
                .all(|c| c.is_ascii_digit() || b" .,+-%/".contains(&c)),
            _ => false,
        };
    }
    value
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'#' || c == b'-')
}

fn safe_style(value: &str) -> bool {
    value
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .all(|decl| {
            let Some((name, value)) = decl.split_once(':') else {
                return false;
            };
            match name.trim() {
                "fill" | "stroke" | "stop-color" | "flood-color" | "color" => safe_paint(value),
                "opacity" | "fill-opacity" | "stroke-opacity" | "stop-opacity"
                | "flood-opacity" => unit_channel(value),
                "mask-type" | "mix-blend-mode" | "isolation" => value
                    .trim()
                    .bytes()
                    .all(|c| c.is_ascii_alphabetic() || c == b'-'),
                _ => false,
            }
        })
}

fn validate_element(node: Node<'_, '_>) -> Result<(), String> {
    let tag = node.tag_name().name();
    if node.tag_name().namespace() != Some(SVG)
        || !matches!(
            tag,
            "svg"
                | "g"
                | "defs"
                | "symbol"
                | "use"
                | "path"
                | "rect"
                | "circle"
                | "ellipse"
                | "line"
                | "polyline"
                | "polygon"
                | "linearGradient"
                | "radialGradient"
                | "stop"
                | "clipPath"
                | "mask"
                | "pattern"
                | "title"
                | "desc"
                | "filter"
                | "feGaussianBlur"
                | "feOffset"
                | "feBlend"
                | "feComposite"
                | "feColorMatrix"
                | "feFlood"
                | "feMerge"
                | "feMergeNode"
                | "feDropShadow"
        )
    {
        return Err(format!(
            "Unsupported SVG element <{tag}>. Export a vector-only Figma layer with text outlined."
        ));
    }
    for attr in node.attributes() {
        let name = attr.name();
        let value = attr.value();
        let supported = match (attr.namespace(), name) {
            (None | Some(XLINK), "href") => local_id(value),
            (None, "style") => safe_style(value),
            (
                None,
                "fill" | "stroke" | "color" | "stop-color" | "flood-color" | "clip-path" | "mask"
                | "filter",
            ) => safe_paint(value),
            (
                None,
                "id"
                | "width"
                | "height"
                | "viewBox"
                | "preserveAspectRatio"
                | "d"
                | "x"
                | "y"
                | "x1"
                | "y1"
                | "x2"
                | "y2"
                | "cx"
                | "cy"
                | "r"
                | "rx"
                | "ry"
                | "fx"
                | "fy"
                | "fr"
                | "points"
                | "pathLength"
                | "transform"
                | "opacity"
                | "fill-rule"
                | "fill-opacity"
                | "clip-rule"
                | "stroke-width"
                | "stroke-opacity"
                | "stroke-linecap"
                | "stroke-linejoin"
                | "stroke-miterlimit"
                | "stroke-dasharray"
                | "stroke-dashoffset"
                | "vector-effect"
                | "display"
                | "visibility"
                | "overflow"
                | "version"
                | "gradientUnits"
                | "gradientTransform"
                | "spreadMethod"
                | "offset"
                | "stop-opacity"
                | "clipPathUnits"
                | "maskUnits"
                | "maskContentUnits"
                | "mask-type"
                | "patternUnits"
                | "patternContentUnits"
                | "patternTransform"
                | "filterUnits"
                | "primitiveUnits"
                | "color-interpolation-filters"
                | "in"
                | "in2"
                | "result"
                | "stdDeviation"
                | "dx"
                | "dy"
                | "mode"
                | "operator"
                | "k1"
                | "k2"
                | "k3"
                | "k4"
                | "type"
                | "values"
                | "flood-opacity",
            ) => true,
            _ => false,
        };
        if !supported {
            return Err(format!(
                "Unsupported SVG attribute or value: {name} on <{tag}>. Use static vector shapes with local references."
            ));
        }
    }
    Ok(())
}

fn positive_length(input: &str) -> Result<f64, String> {
    let input = input.trim();
    input
        .strip_suffix("px")
        .unwrap_or(input)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.0 && *n <= 100_000.0)
        .ok_or_else(|| {
            "SVG dimensions must be positive numbers up to 100000 in px or user units".into()
        })
}

fn dimensions(root: Node<'_, '_>) -> Result<(f64, f64), String> {
    let view_box = root
        .attribute("viewBox")
        .map(|v| -> Result<_, String> {
            let bounds: Vec<_> = v
                .split(|c: char| c.is_ascii_whitespace() || c == ',')
                .filter(|n| !n.is_empty())
                .collect();
            if bounds.len() != 4
                || !bounds[..2]
                    .iter()
                    .all(|s| s.parse::<f64>().is_ok_and(f64::is_finite))
            {
                return Err("Invalid SVG viewBox".into());
            }
            Ok((positive_length(bounds[2])?, positive_length(bounds[3])?))
        })
        .transpose()?;
    let width = root.attribute("width").map(positive_length).transpose()?;
    let height = root.attribute("height").map(positive_length).transpose()?;
    match (width, height, view_box) {
        (Some(w), Some(h), _) => Ok((w, h)),
        (None, None, Some(size)) => Ok(size),
        _ => Err("Provide an SVG with both width and height, or a viewBox alone".into()),
    }
}

pub(crate) fn animate_svg(
    svg: &str,
    motion: Motion,
    mut edits: MotionEdit,
    size: Option<CanvasSize>,
) -> Result<String, String> {
    edits.validate()?;
    if svg.len() > 1024 * 1024 {
        return Err("SVG export exceeds 1 MiB; select a smaller Figma node".into());
    }
    if svg.contains("<!DOCTYPE") {
        return Err("SVG document types are unsupported".into());
    }
    let options = ParsingOptions {
        nodes_limit: 24_000,
        ..Default::default()
    };
    let doc = Document::parse_with_options(svg, options)
        .map_err(|_| "Invalid or oversized SVG XML".to_string())?;
    if doc.descendants().any(|node| node.is_pi()) {
        return Err("SVG processing instructions are unsupported".into());
    }
    let root = doc.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG) {
        return Err("Expected an SVG root in the SVG namespace".into());
    }
    for node in doc.descendants().filter(Node::is_element) {
        validate_element(node)?;
    }
    let (width, height) = dimensions(root)?;
    let (default_ms, easing, playback, frames) = match motion {
        Motion::Spin => {
            // Keep even a full-bleed rectangle inside its original viewport during rotation.
            let fit = width.min(height) / width.hypot(height);
            (
                1200,
                Easing::Linear,
                Playback::Loop,
                format!(
                    "from{{transform:scale({fit}) rotate(0deg)}}to{{transform:scale({fit}) rotate(360deg)}}"
                ),
            )
        }
        Motion::Pulse => (
            1000,
            Easing::EaseInOut,
            Playback::Loop,
            "50%{transform:scale(.84);opacity:.7}".into(),
        ),
        Motion::Rise => (
            540,
            Easing::EaseOut,
            Playback::Once,
            "from{transform:translateY(6%) scale(.86);opacity:.6}to{transform:none;opacity:1}"
                .into(),
        ),
        Motion::Fall => (
            540,
            Easing::EaseOut,
            Playback::Once,
            "from{transform:translateY(-6%) scale(.86);opacity:.6}to{transform:none;opacity:1}"
                .into(),
        ),
    };
    let ms = edits.duration_ms.take().unwrap_or(default_ms);
    let style = if edits == MotionEdit::default() {
        let timing = easing.css();
        let count = playback.css();
        format!(
            "@media (prefers-reduced-motion:no-preference){{image{{transform-box:fill-box;transform-origin:center;animation:motion {ms}ms {timing} {count}}}@keyframes motion{{{frames}}}}}image:target{{animation:none}}"
        )
    } else {
        let mut recipe = MotionEdit::from_native(ms, easing, playback, "12px 12px", &frames);
        recipe.override_with(edits)?;
        recipe.css("image", "image:target")
    };
    // A separate SVG image document preserves the export's viewBox, paint servers and local IDs.
    let image = STANDARD.encode(&svg[root.range()]);
    let (canvas_width, canvas_height) = size.map_or((width, height), |s| {
        (f64::from(s.width.get()), f64::from(s.height.get()))
    });
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{canvas_width}" height="{canvas_height}" viewBox="0 0 {width} {height}">
<style>{style}</style>
<image id="still" width="{width}" height="{height}" href="data:image/svg+xml;base64,{image}"/>
</svg>
"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTOR: &str = include_str!("../tests/fixtures/figma-icon.svg");

    fn animate_with_duration(
        svg: &str,
        motion: Motion,
        duration_ms: Option<u32>,
    ) -> Result<String, String> {
        animate_svg(
            svg,
            motion,
            MotionEdit {
                duration_ms,
                ..Default::default()
            },
            None,
        )
    }

    #[test]
    fn accepts_figma_color_profiles_and_static_opacity() {
        for style in [
            "fill:#00BEAA;fill:color(display-p3 0.0000 0.7451 0.6667);fill-opacity:1;",
            "stroke:color(srgb 0 50% 1 / 80%);stroke-opacity:0.5",
        ] {
            let source = format!(
                r#"<svg xmlns="{SVG}" viewBox="0 0 24 24"><path d="M1 1h6v6z" style="{style}"/></svg>"#
            );
            assert!(
                animate_with_duration(&source, Motion::Rise, None).is_ok(),
                "{style}"
            );
        }
    }

    #[test]
    fn preserves_the_original_vector_document_and_sets_motion() {
        for (motion, timing) in [
            (Motion::Spin, "linear infinite"),
            (Motion::Pulse, "ease-in-out infinite"),
            (Motion::Rise, "ease-out 1"),
            (Motion::Fall, "ease-out 1"),
        ] {
            let result = animate_with_duration(VECTOR, motion, Some(770)).unwrap();
            let xml = Document::parse(&result).unwrap();
            let image = xml
                .descendants()
                .find(|n| n.has_tag_name((SVG, "image")))
                .unwrap();
            assert_eq!(image.attribute("id"), Some("still"));
            let payload = image
                .attribute("href")
                .unwrap()
                .strip_prefix("data:image/svg+xml;base64,")
                .unwrap();
            assert_eq!(STANDARD.decode(payload).unwrap(), VECTOR.trim().as_bytes());
            assert!(result.contains(&format!("770ms {timing}")));
            assert_eq!(
                result,
                animate_with_duration(VECTOR, motion, Some(770)).unwrap()
            );
        }
    }

    #[test]
    fn refuses_unsupported_svg_and_invalid_options() {
        for fragment in [
            r#"<script/>"#,
            r#"<foreignObject/>"#,
            r#"<image href="https://example.invalid/photo"/>"#,
            r#"<use href="file:///tmp/file"/>"#,
            r#"<path onload="void(0)"/>"#,
            r#"<path fill="url(https://example.invalid/color)"/>"#,
            r#"<path style="fill:u\72l(other)"/>"#,
            r#"<path style="fill:color(display-p3 0 0 var(--channel))"/>"#,
            r#"<path style="fill:color(srgb 0 0 1 / url(#opacity))"/>"#,
            r#"<path style="fill:color(unknown 0 0 0)"/>"#,
            r#"<path style="fill:color(display-p3 1 2)"/>"#,
            r#"<path style="fill-opacity:url(#opacity)"/>"#,
            r#"<g xml:base="https://example.invalid/"/>"#,
        ] {
            assert!(
                animate_with_duration(
                    &format!(r#"<svg xmlns="{SVG}" viewBox="0 0 24 24">{fragment}</svg>"#),
                    Motion::Rise,
                    None
                )
                .is_err(),
                "{fragment}"
            );
        }
        assert!(
            animate_with_duration(&format!("<!DOCTYPE svg>{VECTOR}"), Motion::Pulse, None).is_err()
        );
        assert!(
            animate_with_duration(
                &format!("<?xml-stylesheet href='remote'?>{VECTOR}"),
                Motion::Pulse,
                None
            )
            .is_err()
        );
        assert!(animate_with_duration(VECTOR, Motion::Spin, Some(99)).is_err());
        assert!(animate_with_duration(VECTOR, Motion::Spin, Some(10_001)).is_err());
    }
}

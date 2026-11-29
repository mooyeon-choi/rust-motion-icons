mod canvas_size;
mod figma;
mod icons;
mod imported;
mod mcp;
mod motion_edit;
mod preview;

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use canvas_size::CanvasSize;
use clap::{Parser, Subcommand};
use icons::{Detail, Preset};

#[derive(Parser)]
#[command(version, about = "Generate lightweight animated SVG icons")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve animation tools over MCP using standard input and output.
    Mcp,
    /// List the available presets and their playback settings.
    List {
        /// Match words in a preset name, label, meaning or category.
        #[arg(long)]
        query: Option<String>,
        /// Only list presets in this category.
        #[arg(long)]
        category: Option<String>,
        /// Filter by available artwork, e.g. --detail detailed.
        #[arg(long, value_enum, default_value = "auto")]
        detail: Detail,
        /// Only list presets with artwork composed for widescreen (16:9).
        #[arg(long)]
        wide: bool,
    },
    /// Write one standalone animated SVG.
    Generate {
        #[arg(value_enum)]
        preset: Preset,
        /// Stroke color in #RRGGBB format.
        #[arg(long, value_parser = parse_color)]
        color: Option<String>,
        /// Duration of one cycle (100 to 10,000 milliseconds).
        #[arg(long, value_parser = clap::value_parser!(u32).range(100..=10_000))]
        duration_ms: Option<u32>,
        /// Output canvas in pixels, e.g. 512 or 320x96. Defaults to 24x24.
        #[arg(long)]
        size: Option<CanvasSize>,
        /// Select the artwork independently of the canvas size.
        #[arg(long, value_enum, default_value = "auto")]
        detail: Detail,
        /// SVG destination. Parent directories are created if needed.
        #[arg(long)]
        out: PathBuf,
    },
    /// Write a self-contained HTML preview of every preset.
    Preview {
        /// HTML destination. Parent directories are created if needed.
        #[arg(long)]
        out: PathBuf,
    },
}

fn parse_color(value: &str) -> Result<String, String> {
    if value.len() == 7
        && value.starts_with('#')
        && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        Ok(value.to_ascii_uppercase())
    } else {
        Err("use a six-digit RGB color such as '#167D52'".into())
    }
}

fn write_file(out: &Path, contents: &str) -> io::Result<()> {
    let dir = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o644));
    }
    let mut temp = builder.tempfile_in(dir)?;
    temp.write_all(contents.as_bytes())?;
    temp.persist(out)?;
    Ok(())
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Command::Mcp => {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?
                .block_on(mcp::serve())?;
        }
        Command::List {
            query,
            category,
            detail,
            wide,
        } => {
            let mut stdout = io::stdout().lock();
            writeln!(stdout, "프리셋\t이름\t용도\t재생\t주기\t분류")?;
            for preset in Preset::matching(query.as_deref(), category.as_deref(), detail, wide) {
                writeln!(
                    stdout,
                    "{}\t{}\t{}\t{}\t{}ms\t{}",
                    preset.name(),
                    preset.label(),
                    preset.meaning(),
                    preset.playback(),
                    preset.duration_ms(),
                    preset.category()
                )?;
            }
        }
        Command::Generate {
            preset,
            color,
            duration_ms,
            size,
            detail,
            out,
        } => {
            let drawing = preset.select_detail(detail, size)?;
            write_file(&out, &drawing.render(color.as_deref(), duration_ms, size))?;
        }
        Command::Preview { out } => write_file(&out, &preview::render())?,
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rust-motion-icons: {error}");
            ExitCode::FAILURE
        }
    }
}

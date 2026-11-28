use std::{fs, io::Write, path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(version, about = "Generate lightweight animated SVG icons")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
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
        /// SVG destination. Parent directories are created if needed.
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Preset {
    Loader,
    Check,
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

impl Preset {
    fn render(self, color: Option<&str>, duration_ms: Option<u32>) -> String {
        let (default_color, animation, keyframes, shape) = match self {
            Self::Loader => (
                "#315EBD",
                format!("spin {}ms linear infinite", duration_ms.unwrap_or(900)),
                "@keyframes spin{to{transform:rotate(360deg)}}",
                "M12 3a9 9 0 1 1-9 9",
            ),
            Self::Check => (
                "#167D52",
                format!("appear {}ms ease-out 1", duration_ms.unwrap_or(480)),
                "@keyframes appear{from{opacity:0;transform:scale(.65)}to{opacity:1;transform:scale(1)}}",
                "m4 12 5 5L20 6",
            ),
        };
        let color = color.unwrap_or(default_color);
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
<style>@media (prefers-reduced-motion:no-preference){{path{{transform-origin:12px 12px;animation:{animation}}}{keyframes}}}path:target{{animation:none}}</style>
<path id="still" d="{shape}"/>
</svg>
"#
        )
    }
}

fn run(cli: Cli) -> std::io::Result<()> {
    let Command::Generate {
        preset,
        color,
        duration_ms,
        out,
    } = cli.command;
    let dir = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    fs::create_dir_all(dir)?;
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o644));
    }
    let mut temp = builder.tempfile_in(dir)?;
    temp.write_all(preset.render(color.as_deref(), duration_ms).as_bytes())?;
    temp.persist(&out)?;
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Could not write SVG: {error}");
            ExitCode::FAILURE
        }
    }
}

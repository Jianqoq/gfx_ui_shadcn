use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    name = "cargo gfx-ui-shadcn",
    version,
    about = "Add native shadcn component source to your Rust project"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Create source-installation configuration and the native theme foundation.
    Init {
        #[command(flatten)]
        project: Project,
        #[arg(long, default_value = "ui")]
        module: String,
        #[arg(long)]
        backend: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Add components and all actual native source dependencies; preserve local edits.
    Add {
        #[command(flatten)]
        project: Project,
        #[arg(required = true)]
        components: Vec<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Show the complete pinned registry and implementation status.
    List,
    /// Print license notices for the executable and the bundled component sources.
    Licenses,
}
#[derive(clap::Args)]
struct Project {
    #[arg(long)]
    manifest_path: Option<PathBuf>,
    #[arg(short, long)]
    package: Option<String>,
}
fn run() -> anyhow::Result<()> {
    let mut args = std::env::args_os().collect::<Vec<_>>();
    if args.get(1).is_some_and(|a| a == "gfx-ui-shadcn") {
        args.remove(1);
    }
    let cli = Cli::parse_from(args);
    match cli.command {
        Command::Licenses => cargo_gfx_ui_shadcn::write_licenses(std::io::stdout().lock())?,
        Command::List => {
            for entry in cargo_gfx_ui_shadcn::registry::Registry::load()?.components() {
                println!("{:<22} {}", entry.name, entry.status);
            }
        }
        Command::Init {
            project,
            module,
            backend,
            dry_run,
        } => {
            let p = cargo_gfx_ui_shadcn::project::Project::discover(
                project.manifest_path.as_deref(),
                project.package.as_deref(),
            )?;
            let config = cargo_gfx_ui_shadcn::project::Configuration::new(module, backend)?;
            cargo_gfx_ui_shadcn::install::run(&p, Some(config), &[], dry_run)?;
        }
        Command::Add {
            project,
            components,
            dry_run,
        } => {
            let p = cargo_gfx_ui_shadcn::project::Project::discover(
                project.manifest_path.as_deref(),
                project.package.as_deref(),
            )?;
            cargo_gfx_ui_shadcn::install::run(&p, None, &components, dry_run)?;
        }
    }
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

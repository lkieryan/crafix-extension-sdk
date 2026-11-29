mod build;
mod dev;
mod init;
mod project;
mod wit_snapshots;

use anyhow::{Context, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use clap::{Parser, Subcommand};
use crafyx_extension_package::{PackageLimits, SigningIdentity, pack};
use project::LoadedProject;
use std::{fs, io::Read, path::PathBuf};

#[derive(Parser)]
#[command(
    name = "crafyx-extension",
    version,
    about = "Build and validate Crafyx extensions"
)]
struct Args {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Init {
        directory: PathBuf,
        #[arg(long, default_value = "music-provider", value_parser = ["music-provider"])]
        template: String,
        #[arg(long)]
        sdk_path: Option<PathBuf>,
    },
    Build {
        #[arg(long, default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value = "dist/package")]
        output: PathBuf,
        #[arg(long, default_value = "target")]
        target_dir: PathBuf,
        #[arg(long)]
        release: bool,
    },
    Check {
        #[arg(long, default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value = "target")]
        target_dir: PathBuf,
    },
    Pack {
        #[arg(long, default_value = ".")]
        project: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "target")]
        target_dir: PathBuf,
        #[arg(long)]
        key_id: String,
        #[arg(long)]
        key_file: PathBuf,
    },
    Dev {
        #[arg(long, default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value = "target")]
        target_dir: PathBuf,
        #[arg(long)]
        endpoint: String,
        #[arg(long)]
        token_file: PathBuf,
        #[arg(long)]
        once: bool,
    },
}

fn main() {
    if let Err(error) = execute(Args::parse()) {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn execute(args: Args) -> anyhow::Result<()> {
    match args.command {
        Command::Init {
            directory,
            sdk_path,
            ..
        } => init::init(&directory, sdk_path.as_deref()),
        Command::Build {
            project,
            output,
            target_dir,
            release,
        } => {
            println!(
                "{}",
                build::build(
                    &LoadedProject::read(&project)?,
                    &output,
                    &target_dir,
                    release
                )?
                .display()
            );
            Ok(())
        }
        Command::Check {
            project,
            target_dir,
        } => {
            fs::create_dir_all(&target_dir)?;
            build::check(&LoadedProject::read(&project)?, &target_dir)
        }
        Command::Pack {
            project,
            output,
            target_dir,
            key_id,
            key_file,
        } => {
            let source = LoadedProject::read(&project)?;
            let key_path = key_file.canonicalize()?;
            if key_path.starts_with(&source.root) {
                bail!("signing key must be outside the extension project");
            }
            let mut bytes = Vec::new();
            fs::File::open(&key_path)?
                .take(1025)
                .read_to_end(&mut bytes)?;
            if bytes.len() > 1024 {
                bail!("signing key file exceeds size limit");
            }
            let secret: [u8; 32] = if bytes.len() == 32 {
                bytes
                    .try_into()
                    .map_err(|_| anyhow::anyhow!("invalid key"))?
            } else {
                STANDARD
                    .decode(std::str::from_utf8(&bytes)?.trim())?
                    .try_into()
                    .map_err(|_| anyhow::anyhow!("signing key must contain 32 bytes"))?
            };
            let identity = SigningIdentity::new(key_id, secret)?;
            let parent = output
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(std::path::Path::new("."));
            fs::create_dir_all(parent)?;
            let temp = tempfile::Builder::new()
                .prefix(".extension-pack-")
                .tempdir_in(parent)?;
            let artifacts = build::build(&source, &temp.path().join("package"), &target_dir, true)?;
            pack(&artifacts, &output, &identity, PackageLimits::default())
                .context("signing extension package")?;
            println!("Packed {}", output.display());
            Ok(())
        }
        Command::Dev {
            project,
            target_dir,
            endpoint,
            token_file,
            once,
        } => dev::dev(&project, &target_dir, &endpoint, &token_file, once),
    }
}

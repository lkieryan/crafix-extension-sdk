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
use serde::Serialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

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
        #[arg(long, default_value = "music-provider", value_parser = ["music-provider", "playback-scene"])]
        template: String,
        #[arg(long)]
        sdk_path: Option<PathBuf>,
        /// Remote UI module version for playback-scene (default 0.4.0)
        #[arg(long)]
        sdk_version: Option<String>,
        /// Exact NSH runtime MAJOR.MINOR.PATCH, e.g. 0.9.0 (music-provider defaults to 0.7.0, playback-scene to 0.8.0)
        #[arg(
            long,
            default_value = "0.7.0",
            default_value_if("template", "playback-scene", "0.8.0"),
            hide_default_value = true
        )]
        nsh_version: semver::Version,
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
    PublicKey {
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

#[derive(Serialize)]
struct PublicKeyExport<'a> {
    id: &'a str,
    algorithm: &'static str,
    public_key_base64: String,
}

fn read_signing_identity(key_id: String, key_path: &Path) -> anyhow::Result<SigningIdentity> {
    let mut bytes = Vec::new();
    fs::File::open(key_path)?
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
    SigningIdentity::new(key_id, secret)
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
            template,
            sdk_version,
            nsh_version,
        } => init::init(
            &directory,
            sdk_path.as_deref(),
            &template,
            sdk_version.as_deref(),
            &nsh_version,
        ),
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
            let identity = read_signing_identity(key_id, &key_path)?;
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
        Command::PublicKey { key_id, key_file } => {
            let identity = read_signing_identity(key_id, &key_file)?;
            println!(
                "{}",
                serde_json::to_string(&PublicKeyExport {
                    id: &identity.key_id,
                    algorithm: "ed25519",
                    public_key_base64: STANDARD.encode(identity.public_key()),
                })?
            );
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

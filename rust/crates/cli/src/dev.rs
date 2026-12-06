use crate::{build, project::LoadedProject};
use anyhow::{Context, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use crafyx_extension_package::{Checksums, PackageInventory, PackageLimits, package_digest};
use extension_core::development::*;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    net::SocketAddr,
    path::Path,
    sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError},
    time::Duration,
};

pub fn dev(
    project: &Path,
    target: &Path,
    endpoint: &str,
    token_file: &Path,
    once: bool,
) -> anyhow::Result<()> {
    let address: SocketAddr = endpoint
        .parse()
        .context("development endpoint must be a numeric loopback IP:port")?;
    if !address.ip().is_loopback() {
        bail!("development endpoint must be loopback");
    }
    let mut token = String::new();
    fs::File::open(token_file)?
        .take(4097)
        .read_to_string(&mut token)?;
    if token.len() > 4096 {
        bail!("development token file exceeds size limit");
    }
    let token = token.trim();
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_graphic()) {
        bail!("invalid development session token file");
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .max_redirects(0)
        .proxy(None)
        .build()
        .into();
    let url = format!("http://{address}{DEVELOPMENT_ENDPOINT}");
    let authorization = format!("Bearer {token}");
    let stop_signal = if once {
        None
    } else {
        Some(stop_signal_receiver()?)
    };
    let project_manifest = LoadedProject::read(project)?;
    let has_scene = project_manifest
        .manifest
        .entries
        .values()
        .any(|entry| entry.contract == extension_core::EntryContract::PlaybackScene);
    let mut handshake = agent.get(&url).header("Authorization", &authorization);
    if has_scene {
        handshake = handshake.header("X-Crafyx-Scene-Protocol", "1");
    }
    let hello: DevelopmentHandshake = handshake
        .call()
        .context("the player development host is unavailable")?
        .body_mut()
        .read_json()?;
    if hello.protocol_version != DEVELOPMENT_PROTOCOL_VERSION
        || hello.manifest_schema != 3
        || hello.page_protocol != extension_core::page::PAGE_PROTOCOL_VERSION
    {
        bail!("player does not support this SDK's development, manifest or page protocol");
    }
    if has_scene
        && hello.scene_protocol != Some(extension_core::scene::PLAYBACK_SCENE_PROTOCOL_VERSION)
    {
        bail!("player does not support this SDK's playback scene protocol");
    }
    fs::create_dir_all(target)?;
    let target = target.canonicalize()?;
    let source = project.canonicalize()?;
    let mut last_attempt = String::new();
    let mut last_confirmed_session = None;
    let mut session: Option<(String, u32)> = None;
    let run = (|| -> anyhow::Result<()> {
        loop {
            if let Some(receiver) = &stop_signal {
                match receiver.try_recv() {
                    Ok(()) => break,
                    Err(TryRecvError::Disconnected) => {
                        bail!("development stop signal handler disconnected")
                    }
                    Err(TryRecvError::Empty) => {}
                }
            }
            let fingerprint = fingerprint(&source, &target)?;
            if fingerprint != last_attempt {
                last_attempt = fingerprint;
                match publish(&agent, &url, &authorization, &source, &target) {
                    Ok(receipt) => {
                        println!("Development surface opened ({})", receipt.package_digest);
                        last_confirmed_session = Some(receipt.session_id.clone());
                        session = Some((receipt.session_id, 0));
                    }
                    Err(error) if !once => {
                        eprintln!(
                            "Development build failed: {error:#}. Waiting for source changes."
                        )
                    }
                    Err(error) => return Err(error),
                }
            }
            if let Some((session_id, cursor)) = &mut session {
                let events: DevelopmentEvents = agent
                    .get(&format!("{url}/events"))
                    .query("session_id", session_id.as_str())
                    .query("after", cursor.to_string())
                    .header("Authorization", &authorization)
                    .call()
                    .context("reading player development diagnostics")?
                    .body_mut()
                    .read_json()?;
                if events.session_id != *session_id || events.next_cursor < *cursor {
                    bail!("invalid development diagnostics cursor or session");
                }
                let mut previous = *cursor;
                for event in events.events {
                    if event.sequence <= previous || event.sequence > events.next_cursor {
                        bail!("invalid development diagnostic sequence");
                    }
                    previous = event.sequence;
                    print_event(event);
                }
                *cursor = events.next_cursor;
                if events.state == DevelopmentSessionState::Closed {
                    if once {
                        bail!("player closed the development session");
                    }
                    eprintln!("Development page closed. Waiting for source changes.");
                    session = None;
                }
            }

            if once {
                break;
            }
            match stop_signal
                .as_ref()
                .expect("continuous development installs a stop signal handler")
                .recv_timeout(Duration::from_secs(1))
            {
                Ok(()) => break,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    bail!("development stop signal handler disconnected")
                }
            }
        }
        Ok(())
    })();

    if once {
        return run;
    }
    let stop = last_confirmed_session
        .as_deref()
        .map(|session_id| stop_preview(&agent, &url, &authorization, session_id));
    match (run, stop) {
        (Ok(()), None | Some(Ok(()))) => Ok(()),
        (Err(error), None | Some(Ok(()))) => Err(error),
        (Ok(()), Some(Err(error))) => Err(error.context("closing the development preview")),
        (Err(error), Some(Err(stop_error))) => Err(error.context(format!(
            "failed to close the development preview: {stop_error:#}"
        ))),
    }
}

fn stop_signal_receiver() -> anyhow::Result<Receiver<()>> {
    let (sender, receiver) = mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = sender.send(());
    })
    .context("registering the development stop signal handler")?;
    Ok(receiver)
}

fn stop_preview(
    agent: &ureq::Agent,
    url: &str,
    authorization: &str,
    session_id: &str,
) -> anyhow::Result<()> {
    let response = agent
        .delete(url)
        .query("session_id", session_id)
        .header("Authorization", authorization)
        .config()
        .http_status_as_error(false)
        .build()
        .call()
        .context("stopping the player development session")?;
    let status = response.status().as_u16();
    if status != 204 {
        bail!("player rejected the development stop request ({status})");
    }
    Ok(())
}

fn publish(
    agent: &ureq::Agent,
    url: &str,
    authorization: &str,
    source: &Path,
    target: &Path,
) -> anyhow::Result<DevelopmentReceipt> {
    let loaded = LoadedProject::read(source)?;
    let temp = tempfile::Builder::new()
        .prefix(".extension-dev-")
        .tempdir_in(target)?;
    let artifacts = build::build(&loaded, &temp.path().join("package"), target, false)?;
    let inventory = PackageInventory::read(&artifacts, PackageLimits::default())?;
    let contents: BTreeMap<_, _> = inventory
        .files
        .into_iter()
        .map(|(name, path)| Ok((name, fs::read(path)?)))
        .collect::<anyhow::Result<_>>()?;
    let checksums = Checksums::from_contents(&contents).to_bytes()?;
    let digest = package_digest(&checksums);
    let package = DevelopmentPackage {
        package_digest: digest.clone(),
        checksums_base64: STANDARD.encode(checksums),
        files: contents
            .into_iter()
            .map(|(name, bytes)| (name, STANDARD.encode(bytes)))
            .collect(),
    };
    let mut response = agent
        .put(url)
        .header("Authorization", authorization)
        .config()
        // The reply follows package installation, cold WASM registration and the first page frame.
        .timeout_global(Some(Duration::from_secs(120)))
        .http_status_as_error(false)
        .build()
        .send_json(&package)
        .context("publishing the development package")?;
    if !response.status().is_success() {
        let status = response.status();
        if let Ok(diagnostics) = response
            .body_mut()
            .with_config()
            .limit(65536)
            .read_json::<DevelopmentEvents>()
        {
            for event in diagnostics.events {
                print_event(event);
            }
        }
        bail!("player rejected development package ({status})");
    }
    let receipt: DevelopmentReceipt = response.body_mut().read_json()?;
    let has_scene = loaded
        .manifest
        .entries
        .values()
        .any(|entry| entry.contract == extension_core::EntryContract::PlaybackScene);
    if receipt.package_digest != digest
        || receipt.session_id.is_empty()
        || if has_scene {
            !receipt.playback_scene_opened
        } else {
            !receipt.configuration_page_opened
        }
    {
        bail!("player did not confirm the matching development surface session");
    }
    Ok(receipt)
}

fn print_event(event: DevelopmentEvent) {
    let clean = |s: &str| {
        s.chars()
            .filter(|c| !c.is_control())
            .take(1024)
            .collect::<String>()
    };
    let location = event
        .location
        .map(|v| format!(" {}:{}:{}", clean(&v.file), v.line, v.column.unwrap_or(1)))
        .unwrap_or_default();
    eprintln!(
        "[{:?}/{:?}]{location} {}",
        event.source,
        event.level,
        clean(&event.message)
    );
}

fn fingerprint(root: &Path, target: &Path) -> anyhow::Result<String> {
    let mut hash = Sha256::new();
    for entry in walkdir::WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            !entry.path().starts_with(target)
                && !matches!(
                    entry.file_name().to_str(),
                    Some(".git" | ".nsh" | "node_modules" | "dist" | "target")
                )
        })
    {
        let entry = entry?;
        if entry.file_type().is_file() {
            hash.update(
                entry
                    .path()
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .as_bytes(),
            );
            hash.update(fs::read(entry.path())?);
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

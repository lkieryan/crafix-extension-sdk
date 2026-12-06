use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::Command,
};

fn scene(root: &std::path::Path) -> std::path::PathBuf {
    let source = root.join("scene");
    fs::create_dir_all(source.join("ui")).unwrap();
    fs::create_dir_all(source.join("assets")).unwrap();
    fs::write(
        source.join("extension.toml"),
        r#"schema_version=3
id="test.scene"
name="Scene"
version="1.0.0"
assets=["assets/preview.svg","ui/capabilities.json"]
[entries.scene]
contract="playback_scene"
path="ui/bundle.js"
api_version="1.0.0"
nsh_version="=0.8.0"
supported_hosts=["client"]
[contributes.playback_scenes.main]
entry="scene"
title="Scene"
preview="assets/preview.svg"
"#,
    )
    .unwrap();
    fs::write(
        source.join("extension.build.toml"),
        "[entries.scene]\nkind='artifact'\npath='ui/bundle.js'\n",
    )
    .unwrap();
    fs::write(
        source.join("ui/bundle.js"),
        "console.info('isolated protocol test');",
    )
    .unwrap();
    fs::write(
        source.join("ui/capabilities.json"),
        r#"{"host":["crafyx.extension.scene"]}"#,
    )
    .unwrap();
    fs::write(source.join("assets/preview.svg"), "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 40'><rect width='64' height='40' fill='#17332f'/></svg>").unwrap();
    source
}

fn exercise(
    scene_protocol: bool,
    configuration_opened: bool,
    scene_opened: bool,
) -> std::process::Output {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    let token = temp.path().join("token");
    fs::write(&token, "isolated-development-token").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let steps = if !scene_protocol {
            1
        } else if !scene_opened {
            2
        } else {
            3
        };
        for step in 0..steps {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut length = 0usize;
            let mut requested_scene = false;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if lower.trim() == "x-crafyx-scene-protocol: 1" {
                    requested_scene = true;
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let response = match step {
                0 => {
                    assert!(first.starts_with("GET /v1/extension-development "));
                    assert!(requested_scene);
                    if scene_protocol {
                        serde_json::json!({"protocol_version":1,"manifest_schema":3,"page_protocol":2,"scene_protocol":1})
                    } else {
                        serde_json::json!({"protocol_version":1,"manifest_schema":3,"page_protocol":2})
                    }
                }
                1 => {
                    assert!(first.starts_with("PUT /v1/extension-development "));
                    let package: extension_core::development::DevelopmentPackage =
                        serde_json::from_slice(&body).unwrap();
                    assert!(package.files.contains_key("ui/bundle.js"));
                    serde_json::json!({"session_id":"scene-dev-a","package_digest":package.package_digest,"configuration_page_opened":configuration_opened,"playback_scene_opened":scene_opened})
                }
                _ => {
                    serde_json::json!({"session_id":"scene-dev-a","next_cursor":0,"state":"active","events":[]})
                }
            };
            let body = serde_json::to_vec(&response).unwrap();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    let output = Command::new(env!("CARGO_BIN_EXE_crafyx-extension"))
        .args(["dev", "--project"])
        .arg(source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--endpoint")
        .arg(address.to_string())
        .arg("--token-file")
        .arg(token)
        .arg("--once")
        .output()
        .unwrap();
    server.join().unwrap();
    output
}

#[test]
fn scene_dev_negotiates_and_requires_its_own_opened_receipt() {
    let confirmed = exercise(true, false, true);
    assert!(
        confirmed.status.success(),
        "{}",
        String::from_utf8_lossy(&confirmed.stderr)
    );
    let configuration_only = exercise(true, true, false);
    assert!(!configuration_only.status.success());
    assert!(String::from_utf8_lossy(&configuration_only.stderr).contains("did not confirm"));
    let old_host = exercise(false, false, false);
    assert!(!old_host.status.success());
    assert!(String::from_utf8_lossy(&old_host.stderr).contains("playback scene protocol"));
}

struct HttpRequest {
    line: String,
    body: Vec<u8>,
}

fn read_request(
    stream: &mut std::net::TcpStream,
    expected_token: &str,
) -> Result<HttpRequest, String> {
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|error| format!("could not bound request reads: {error}"))?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|error| error.to_string())?);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|error| format!("could not read request line: {error}"))?;
    if line.is_empty() {
        return Err("received an empty request".to_owned());
    }
    let mut length = 0usize;
    let mut authorization = None;
    let mut authorization_count = 0;
    loop {
        let mut header = String::new();
        reader
            .read_line(&mut header)
            .map_err(|error| format!("could not read request headers: {error}"))?;
        if header.is_empty() {
            return Err("request ended before its headers were complete".to_owned());
        }
        if header == "\r\n" {
            break;
        }
        let lower = header.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            length = value
                .trim()
                .parse()
                .map_err(|error| format!("invalid content length: {error}"))?;
        }
        if let Some(value) = lower.strip_prefix("authorization:") {
            authorization_count += 1;
            authorization = Some(value.trim().to_owned());
        }
    }
    let expected_authorization = format!("bearer {expected_token}");
    if authorization_count != 1 || authorization.as_deref() != Some(expected_authorization.as_str())
    {
        return Err("request did not carry the expected authorization".to_owned());
    }
    let mut body = vec![0; length];
    reader
        .read_exact(&mut body)
        .map_err(|error| format!("could not read request body: {error}"))?;
    Ok(HttpRequest { line, body })
}

struct ChildGuard(std::process::Child);

impl ChildGuard {
    fn wait_timeout(
        &mut self,
        timeout: std::time::Duration,
    ) -> std::io::Result<Option<std::process::ExitStatus>> {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            if let Some(status) = self.0.try_wait()? {
                return Ok(Some(status));
            }
            if std::time::Instant::now() >= deadline {
                return Ok(None);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    fn terminate(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        self.terminate();
    }
}

#[cfg(unix)]
#[test]
fn ctrl_c_closes_the_last_confirmed_development_session() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    let token = temp.path().join("token");
    fs::write(&token, "isolated-development-token").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let (events_seen, events_observed) = std::sync::mpsc::channel();
    let (delete_seen, delete_observed) = std::sync::mpsc::channel();
    let (stop_server, server_stop) = std::sync::mpsc::channel();
    let server = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(45);
        let mut phase = 0;
        let mut event_poll_seen = false;
        loop {
            match server_stop.try_recv() {
                Ok(()) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    if phase != 3 {
                        return Err("server stopped before receiving the session DELETE".to_owned());
                    }
                    return match listener.accept() {
                        Ok(_) => {
                            Err("received another request after the session DELETE".to_owned())
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
                        Err(error) => {
                            Err(format!("could not check for duplicate requests: {error}"))
                        }
                    };
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
            if std::time::Instant::now() >= deadline {
                return Err("timed out waiting for the session DELETE".to_owned());
            }
            let (mut stream, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    continue;
                }
                Err(error) => return Err(format!("could not accept a request: {error}")),
            };
            let request = match read_request(&mut stream, "isolated-development-token") {
                Ok(request) => request,
                Err(error) => return Err(error),
            };
            let is_event_poll = phase == 2
                && request.line
                    == "GET /v1/extension-development/events?session_id=scene-dev-stop-session&after=0 HTTP/1.1\r\n";
            let (status, response) = match phase {
                0 => {
                    if request.line != "GET /v1/extension-development HTTP/1.1\r\n" {
                        return Err(format!(
                            "unexpected negotiation request: {:?}",
                            request.line
                        ));
                    }
                    phase = 1;
                    (
                        "200 OK",
                        serde_json::json!({"protocol_version":1,"manifest_schema":3,"page_protocol":2,"scene_protocol":1}),
                    )
                }
                1 => {
                    if request.line != "PUT /v1/extension-development HTTP/1.1\r\n" {
                        return Err(format!("unexpected install request: {:?}", request.line));
                    }
                    let package: extension_core::development::DevelopmentPackage =
                        match serde_json::from_slice(&request.body) {
                            Ok(package) => package,
                            Err(error) => {
                                return Err(format!("invalid development package: {error}"));
                            }
                        };
                    if !package.files.contains_key("ui/bundle.js") {
                        return Err("install request omitted the scene bundle".to_owned());
                    }
                    phase = 2;
                    (
                        "200 OK",
                        serde_json::json!({"session_id":"scene-dev-stop-session","package_digest":package.package_digest,"configuration_page_opened":false,"playback_scene_opened":true}),
                    )
                }
                2 if request.line
                    == "GET /v1/extension-development/events?session_id=scene-dev-stop-session&after=0 HTTP/1.1\r\n" =>
                {
                    (
                        "200 OK",
                        serde_json::json!({"session_id":"scene-dev-stop-session","next_cursor":0,"state":"active","events":[]}),
                    )
                }
                2 if request.line
                    == "DELETE /v1/extension-development?session_id=scene-dev-stop-session HTTP/1.1\r\n" =>
                {
                    write!(
                        stream,
                        "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n"
                    )
                    .map_err(|error| format!("could not send the DELETE response: {error}"))?;
                    phase = 3;
                    delete_seen.send(()).map_err(|error| error.to_string())?;
                    continue;
                }
                2 => {
                    return Err(format!(
                        "unexpected active-session request: {:?}",
                        request.line
                    ));
                }
                _ => {
                    return Err(format!(
                        "unexpected request after the session DELETE: {:?}",
                        request.line
                    ));
                }
            };
            let response = serde_json::to_vec(&response).unwrap();
            if let Err(error) = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                response.len()
            ) {
                return Err(format!("could not send response headers: {error}"));
            }
            if let Err(error) = stream.write_all(&response) {
                return Err(format!("could not send response body: {error}"));
            }
            if is_event_poll && !event_poll_seen {
                events_seen.send(()).map_err(|error| error.to_string())?;
                event_poll_seen = true;
            }
        }
    });

    let child = match Command::new(env!("CARGO_BIN_EXE_crafyx-extension"))
        .args(["dev", "--project"])
        .arg(source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--endpoint")
        .arg(address.to_string())
        .arg("--token-file")
        .arg(token)
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            let _ = stop_server.send(());
            let _ = server.join();
            panic!("could not start the CLI: {error}");
        }
    };
    let mut child = ChildGuard(child);
    let mut outcome = events_observed
        .recv_timeout(std::time::Duration::from_secs(15))
        .map_err(|error| format!("CLI did not reach the confirmed event poll: {error}"));
    if outcome.is_ok() {
        outcome = Command::new("kill")
            .args(["-INT", &child.0.id().to_string()])
            .status()
            .map_err(|error| format!("could not send SIGINT to the CLI: {error}"))
            .and_then(|status| {
                if status.success() {
                    Ok(())
                } else {
                    Err(format!("SIGINT command exited with {status}"))
                }
            });
    }
    if outcome.is_ok() {
        outcome = delete_observed
            .recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|error| format!("CLI did not close its session after SIGINT: {error}"));
    }
    if outcome.is_ok() {
        outcome = match child.wait_timeout(std::time::Duration::from_secs(10)) {
            Ok(Some(status)) if status.success() => Ok(()),
            Ok(Some(status)) => Err(format!("CLI exited unsuccessfully after SIGINT: {status}")),
            Ok(None) => Err("CLI did not exit within 10 seconds after session deletion".to_owned()),
            Err(error) => Err(format!("could not wait for the CLI: {error}")),
        };
    }
    if outcome.is_err() {
        child.terminate();
    }
    let _ = stop_server.send(());
    let server_result = server
        .join()
        .map_err(|_| "request server thread panicked".to_owned())
        .and_then(|result| result);
    if outcome.is_ok() {
        outcome = server_result;
    }
    if outcome.is_err() {
        child.terminate();
    }
    assert!(outcome.is_ok(), "{}", outcome.unwrap_err());
}

#[derive(Clone, Copy)]
enum EventFailure {
    HttpStatus,
    WrongSession,
}

fn assert_continuous_error_closes_confirmed_session(failure: EventFailure) {
    use std::sync::mpsc;

    const SESSION_ID: &str = "scene-dev-error-session";
    const TOKEN: &str = "isolated-development-token";

    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    let token = temp.path().join("token");
    fs::write(&token, TOKEN).unwrap();
    let stdout_path = temp.path().join("stdout");
    let stderr_path = temp.path().join("stderr");
    let stdout = fs::File::create(&stdout_path).unwrap();
    let stderr = fs::File::create(&stderr_path).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let (delete_seen, delete_observed) = mpsc::channel();
    let (stop_server, server_stop) = mpsc::channel();
    let (server_done, server_completed) = mpsc::channel();
    let server = std::thread::spawn(move || {
        let result = (|| -> Result<(), String> {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            let mut phase = 0;
            let mut event_poll_seen = false;
            loop {
                match server_stop.try_recv() {
                    Ok(()) | Err(mpsc::TryRecvError::Disconnected) => {
                        if phase != 3 || !event_poll_seen {
                            return Err(
                                "server stopped before event failure cleanup completed".to_owned()
                            );
                        }
                        return match listener.accept() {
                            Ok(_) => Err("received a request after the session DELETE".to_owned()),
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
                            Err(error) => {
                                Err(format!("could not check for duplicate requests: {error}"))
                            }
                        };
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                }
                if std::time::Instant::now() >= deadline {
                    return Err("timed out waiting for development error cleanup".to_owned());
                }
                let (mut stream, _) = match listener.accept() {
                    Ok(connection) => connection,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                        continue;
                    }
                    Err(error) => return Err(format!("could not accept a request: {error}")),
                };
                let request = match read_request(&mut stream, "isolated-development-token") {
                    Ok(request) => request,
                    Err(error) => return Err(error),
                };

                let (status, response) = match phase {
                    0 => {
                        if request.line != "GET /v1/extension-development HTTP/1.1\r\n" {
                            return Err(format!(
                                "unexpected negotiation request: {:?}",
                                request.line
                            ));
                        }
                        phase = 1;
                        (
                            "200 OK",
                            serde_json::json!({"protocol_version":1,"manifest_schema":3,"page_protocol":2,"scene_protocol":1}),
                        )
                    }
                    1 => {
                        if request.line != "PUT /v1/extension-development HTTP/1.1\r\n" {
                            return Err(format!("unexpected install request: {:?}", request.line));
                        }
                        let package: extension_core::development::DevelopmentPackage =
                            match serde_json::from_slice(&request.body) {
                                Ok(package) => package,
                                Err(error) => {
                                    return Err(format!("invalid development package: {error}"));
                                }
                            };
                        if !package.files.contains_key("ui/bundle.js") {
                            return Err("install request omitted the scene bundle".to_owned());
                        }
                        phase = 2;
                        (
                            "200 OK",
                            serde_json::json!({"session_id":SESSION_ID,"package_digest":package.package_digest,"configuration_page_opened":false,"playback_scene_opened":true}),
                        )
                    }
                    2 if request.line
                        == format!(
                            "GET /v1/extension-development/events?session_id={SESSION_ID}&after=0 HTTP/1.1\r\n"
                        ) =>
                    {
                        event_poll_seen = true;
                        match failure {
                            EventFailure::HttpStatus => (
                                "503 Service Unavailable",
                                serde_json::json!({"error":"isolated diagnostics failure"}),
                            ),
                            EventFailure::WrongSession => (
                                "200 OK",
                                serde_json::json!({"session_id":"different-session","next_cursor":0,"state":"active","events":[]}),
                            ),
                        }
                    }
                    2 if request.line
                        == format!(
                            "DELETE /v1/extension-development?session_id={SESSION_ID} HTTP/1.1\r\n"
                        ) =>
                    {
                        if !event_poll_seen {
                            return Err("deleted the session before reading diagnostics".to_owned());
                        }
                        if let Err(error) = write!(
                            stream,
                            "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n"
                        ) {
                            return Err(format!("could not send the DELETE response: {error}"));
                        }
                        phase = 3;
                        delete_seen.send(()).map_err(|error| error.to_string())?;
                        continue;
                    }
                    _ => {
                        return Err(format!(
                            "unexpected request in phase {phase}: {:?}",
                            request.line
                        ));
                    }
                };
                let response = serde_json::to_vec(&response).unwrap();
                if let Err(error) = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    response.len()
                ) {
                    return Err(format!("could not send response headers: {error}"));
                }
                if let Err(error) = stream.write_all(&response) {
                    return Err(format!("could not send response body: {error}"));
                }
            }
        })();
        let _ = server_done.send(result);
    });

    let child = Command::new(env!("CARGO_BIN_EXE_crafyx-extension"))
        .args(["dev", "--project"])
        .arg(source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--endpoint")
        .arg(address.to_string())
        .arg("--token-file")
        .arg(token)
        .stdout(std::process::Stdio::from(stdout))
        .stderr(std::process::Stdio::from(stderr))
        .spawn();
    let child = match child {
        Ok(child) => ChildGuard(child),
        Err(error) => {
            let _ = stop_server.send(());
            if server_completed
                .recv_timeout(std::time::Duration::from_secs(5))
                .is_ok()
            {
                let _ = server.join();
            }
            panic!("could not start the CLI: {error}");
        }
    };
    let mut child = child;
    let outcome = (|| -> Result<(), String> {
        delete_observed
            .recv_timeout(std::time::Duration::from_secs(15))
            .map_err(|error| format!("CLI did not DELETE the confirmed session: {error}"))?;
        let status = child
            .wait_timeout(std::time::Duration::from_secs(10))
            .map_err(|error| format!("could not wait for the CLI: {error}"))?
            .ok_or_else(|| "CLI did not exit after the session DELETE".to_owned())?;
        if status.success() {
            return Err("CLI exited successfully after a development error".to_owned());
        }
        let stderr_size = fs::metadata(&stderr_path)
            .map_err(|error| format!("could not inspect CLI stderr: {error}"))?
            .len();
        if stderr_size > 1_048_576 {
            return Err("CLI stderr exceeded the bounded capture size".to_owned());
        }
        let stderr = fs::read_to_string(&stderr_path)
            .map_err(|error| format!("could not read CLI stderr: {error}"))?;
        if matches!(failure, EventFailure::HttpStatus)
            && !stderr.contains("reading player development diagnostics")
        {
            return Err(format!(
                "CLI did not preserve the diagnostics error: {stderr}"
            ));
        }
        let original_error = match failure {
            EventFailure::HttpStatus => "503",
            EventFailure::WrongSession => "invalid development diagnostics cursor or session",
        };
        if !stderr.contains(original_error) {
            return Err(format!(
                "CLI omitted the original diagnostics failure: {stderr}"
            ));
        }
        if stderr.contains("failed to close the development preview") {
            return Err(format!("CLI reported that the 204 DELETE failed: {stderr}"));
        }
        Ok(())
    })();
    if outcome.is_err() {
        child.terminate();
    }
    let _ = stop_server.send(());
    let server_result = match server_completed.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(result) => server
            .join()
            .map_err(|_| "request server thread panicked".to_owned())
            .and_then(|()| result),
        Err(error) => Err(format!(
            "request server did not stop within 5 seconds: {error}"
        )),
    };
    assert!(outcome.is_ok(), "{}", outcome.unwrap_err());
    assert!(server_result.is_ok(), "{}", server_result.unwrap_err());
}

#[test]
fn continuous_scene_dev_errors_close_the_last_confirmed_session() {
    assert_continuous_error_closes_confirmed_session(EventFailure::HttpStatus);
    assert_continuous_error_closes_confirmed_session(EventFailure::WrongSession);
}

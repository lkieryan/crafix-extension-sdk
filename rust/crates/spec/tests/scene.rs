use extension_core::{
    EntryContract, EntryKind, ExtensionManifest, ExtensionPoint, HostKind, RuntimeKind, scene::*,
    scene_settings::*,
};
use serde_json::json;
use std::collections::BTreeMap;

fn bootstrap() -> SceneBootstrap {
    serde_json::from_value(json!({
        "protocol_version":1, "session_id":"scene-a", "package_digest":"ab".repeat(32), "scene_id":"test.scene:main",
        "environment":{"revision":1,"color_scheme":"dark","locale":"zh-CN","viewport":{"width":1200.0,"height":800.0,"scale_factor":2.0},"reduced_motion":false,"visible":true,"monotonic_ms":1000.0,"host_controls_insets":{"top":40.0,"right":0.0,"bottom":0.0,"left":0.0},"bottom_reserve":120.0,"view":"lyrics"},
        "capabilities":["playback_read","lyrics_read","queue_read","resource_read","playback_control","settings_read","settings_write"],
        "state":{"revision":4,"track":{"identity":"library:track-1","title":"Track","artists":["Artist"],"album":"Album","duration_ms":120000.0,"cover_handle":"cover-1","favorite":false},"playback":{"status":"playing","position_ms":5000.0,"anchor_monotonic_ms":1000.0,"rate":1.0,"mode":"sequence"},"lyrics":{"version":"lyrics-3","total_lines":400},"queue":{"version":"queue-2","total_items":500,"current_item_id":"item-1"},"lyrics_preferences":{"translation":true,"phonetic":false,"font_scale":1.0},"capabilities":["pause","resume","seek","next","previous","set_mode","toggle_favorite","start_queue_item"]},
        "settings":{"revision":0,"values":{"compact":false}}
    })).unwrap()
}

fn request(command: serde_json::Value) -> SceneRequest {
    SceneRequest::parse(&serde_json::to_vec(&json!({"session_id":"scene-a","request_id":1,"snapshot_revision":4,"track_id":"library:track-1","command":command})).unwrap()).unwrap()
}

#[test]
fn scene_manifest_is_client_nsh_and_preserves_other_contract_versions() {
    let manifest = r#"schema_version=3
id="test.scene"
name="Scene"
version="1.0.0"
[entries.scene]
contract="playback_scene"
path="ui/bundle.js"
api_version="1.0.0"
nsh_version="=0.8.0"
supported_hosts=["client"]
capabilities=[{kind="playback_read"},{kind="lyrics_read"}]
[contributes.playback_scenes.main]
entry="scene"
title="My scene"
preview="assets/preview.svg"
"#;
    let parsed: ExtensionManifest = toml::from_str(manifest).unwrap();
    let normalized = parsed.normalize().unwrap();
    assert_eq!(normalized.entries["scene"].entry_kind, EntryKind::Nsh);
    assert_eq!(
        normalized.entries["scene"].entry_contract,
        EntryContract::PlaybackScene
    );
    assert_eq!(normalized.entries["scene"].runtime_kind, RuntimeKind::Nsh);
    assert_eq!(
        normalized.contributions[0].point,
        ExtensionPoint::PlaybackScene
    );
    assert!(extension_core::api::wasm_api_contract(EntryContract::PlaybackScene).is_none());
    assert_eq!(
        extension_core::api::wasm_api_contract(EntryContract::AudioProviderComponent)
            .unwrap()
            .sdk_version
            .to_string(),
        "0.3.0"
    );
    let mut invalid = parsed.clone();
    invalid.entries.get_mut("scene").unwrap().supported_hosts = vec![HostKind::Server];
    assert!(invalid.normalize().is_err());
    let mut invalid = parsed;
    invalid
        .entries
        .get_mut("scene")
        .unwrap()
        .capabilities
        .push(extension_core::Capability::SecretsRead);
    assert!(invalid.normalize().is_err());
    assert!(
        toml::from_str::<ExtensionManifest>(&manifest.replace("playback_scenes", "unknown_scenes"))
            .unwrap()
            .normalize()
            .is_err()
    );
}

#[test]
fn range_reads_survive_progress_updates_but_not_document_or_track_changes() {
    let mut snapshot = bootstrap();
    snapshot.validate().unwrap();
    let read = request(json!({"kind":"read_lyrics","version":"lyrics-3","offset":128,"limit":128}));
    snapshot.state.revision = 8;
    snapshot.state.playback.position_ms = 9000.0;
    assert_eq!(read.check_context("scene-a", &snapshot.state), Ok(()));
    snapshot.state.lyrics.version = "lyrics-4".into();
    assert_eq!(
        read.check_context("scene-a", &snapshot.state),
        Err(SceneErrorCode::Conflict)
    );
    let mut snapshot = bootstrap();
    snapshot.state.track.as_mut().unwrap().identity = "library:track-2".into();
    assert_eq!(
        read.check_context("scene-a", &snapshot.state),
        Err(SceneErrorCode::Conflict)
    );
    assert_eq!(
        read.check_context("scene-b", &snapshot.state),
        Err(SceneErrorCode::Expired)
    );
}

#[test]
fn writes_bind_track_identity_and_queue_version_without_replaying() {
    let mut snapshot = bootstrap();
    let next = request(json!({"kind":"playback","operation":{"kind":"next"}}));
    assert_eq!(
        next.command.required_capability(),
        Some(SceneCapability::PlaybackControl)
    );
    assert_eq!(next.check_context("scene-a", &snapshot.state), Ok(()));
    snapshot.state.track = None;
    assert_eq!(
        next.check_context("scene-a", &snapshot.state),
        Err(SceneErrorCode::Conflict)
    );
    let snapshot = bootstrap();
    let start = request(
        json!({"kind":"playback","operation":{"kind":"start_queue_item","item_id":"item-12","queue_version":"queue-old"}}),
    );
    assert_eq!(
        start.check_context("scene-a", &snapshot.state),
        Err(SceneErrorCode::Conflict)
    );
    let mut future = next;
    future.snapshot_revision = 5;
    assert_eq!(
        future.check_context("scene-a", &snapshot.state),
        Err(SceneErrorCode::Conflict)
    );
}

#[test]
fn readiness_is_distinct_from_a_native_frame_and_guards_its_snapshot() {
    let ready = request(json!({"kind":"ready","snapshot_revision":4}));
    assert_eq!(ready.check_context("scene-a", &bootstrap().state), Ok(()));
    let wrong = request(json!({"kind":"ready","snapshot_revision":3}));
    assert_eq!(
        wrong.check_context("scene-a", &bootstrap().state),
        Err(SceneErrorCode::Conflict)
    );
    assert!(serde_json::from_value::<SceneCommand>(json!({"kind":"mounted"})).is_err());
}

#[test]
fn malformed_requests_and_host_paths_are_rejected() {
    for command in [
        json!({"kind":"read_lyrics","version":"v","offset":0,"limit":0}),
        json!({"kind":"read_queue","version":"v","offset":0,"limit":129}),
        json!({"kind":"playback","operation":{"kind":"seek","position_ms":-1}}),
        json!({"kind":"update_settings","expected_revision":0,"values":{"nested":{"x":1}}}),
        json!({"kind":"playback","operation":{"kind":"eval","source":"doSomething()"}}),
    ] {
        let encoded = serde_json::to_vec(&json!({"session_id":"scene-a","request_id":1,"snapshot_revision":4,"track_id":null,"command":command})).unwrap();
        assert!(SceneRequest::parse(&encoded).is_err());
    }
    for source in [
        "/Users/example/cover.jpg",
        "file:///cover.jpg",
        "https://example.invalid/cover.jpg",
        "blob:cover",
        "asset:/../cover",
    ] {
        let bytes = serde_json::to_vec(&json!({"session_id":"scene-a","request_id":1,"result":{"kind":"resource","handle":"cover-1","source":source}})).unwrap();
        assert!(SceneResponse::parse(&bytes).is_err(), "{source}");
    }
    let response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"resource","handle":"cover-1","source":"asset:/scenes/scene-a/cover-1"}});
    SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).unwrap();
    assert!(matches!(
        SceneRequest::parse(&vec![b' '; MAX_SCENE_MESSAGE_BYTES + 1]),
        Err(SceneRequestError::TooLarge)
    ));
}

#[test]
fn full_lyrics_retain_translation_phonetic_and_word_timings() {
    let response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"lyrics","revision":4,"version":"lyrics-3","offset":128,"total":400,"lines":[{"id":"line-128","start_ms":1000.0,"end_ms":4000.0,"text":"Hello world","translation":"你好世界","phonetic":"he-lo","words":[{"start_ms":1000.0,"end_ms":2000.0,"text":"Hello"},{"start_ms":2000.0,"end_ms":4000.0,"text":"world"}]}]}});
    let parsed = SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), response);
}

#[test]
fn clock_interpolates_only_playing_and_clamps_to_duration() {
    let mut state = bootstrap().state;
    assert_eq!(state.position_at(1500.0), 5500.0);
    state.playback.rate = 2.0;
    assert_eq!(state.position_at(1500.0), 6000.0);
    assert_eq!(state.position_at(500000.0), 120000.0);
    state.playback.status = ScenePlaybackStatus::Paused;
    assert_eq!(state.position_at(500000.0), 5000.0);
}

#[test]
fn settings_validate_defaults_and_reject_unknown_or_out_of_range_values() {
    let schema: SceneSettingsSchema = toml::from_str(
        r#"schema_version=1
[fields.compact]
kind="boolean"
title="Compact"
default=false
[fields.scale]
kind="number"
title="Scale"
default=1.0
minimum=0.5
maximum=2.0
[fields.color]
kind="choice"
title="Color"
default="green"
options=[{value="green",title="Green"},{value="purple",title="Purple"}]
"#,
    )
    .unwrap();
    let mut values = schema.defaults().unwrap();
    schema.validate_values(&values).unwrap();
    values.insert("scale".into(), json!(3));
    assert_eq!(schema.validate_values(&values).unwrap_err().field, "scale");
    values.insert("scale".into(), json!(1));
    values.insert("unrelated_host_setting".into(), json!(true));
    assert!(schema.validate_values(&values).is_err());
}

#[test]
fn settings_defaults_and_wire_values_reject_the_aggregate_utf8_budget() {
    let fields = (0..6)
        .map(|index| {
            (
                format!("label_{index}"),
                SceneSettingField::Text {
                    title: format!("Label {index}"),
                    default: "中".repeat(4096),
                    max_length: 4096,
                },
            )
        })
        .collect();
    let schema = SceneSettingsSchema {
        schema_version: 1,
        fields,
    };
    let values: BTreeMap<_, _> = (0..6)
        .map(|index| (format!("label_{index}"), json!("中".repeat(4096))))
        .collect();
    assert!(serde_json::to_vec(&values).unwrap().len() < MAX_SCENE_MESSAGE_BYTES);
    assert!(schema.defaults().is_err());
    assert!(schema.validate_values(&values).is_err());

    let mut snapshot = bootstrap();
    snapshot.settings.values = values.clone();
    assert!(snapshot.validate().is_err());

    let request = json!({"session_id":"scene-a","request_id":1,"snapshot_revision":4,"track_id":null,
        "command":{"kind":"update_settings","expected_revision":0,"values":values}});
    let request = serde_json::to_vec(&request).unwrap();
    assert!(request.len() < MAX_SCENE_MESSAGE_BYTES);
    assert!(SceneRequest::parse(&request).is_err());

    let response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"settings",
        "settings":{"revision":1,"values":values}}});
    assert!(SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).is_err());

    let event = json!({"session_id":"scene-a","event":{"kind":"settings",
        "settings":{"revision":1,"values":values}}});
    assert!(SceneEvent::parse(&serde_json::to_vec(&event).unwrap()).is_err());
}

#[test]
fn settings_budget_counts_compact_json_utf8_bytes_and_accepts_recovery() {
    let lengths: Vec<_> = (0..16)
        .map(|index| if index == 15 { 3951 } else { 4096 })
        .collect();
    let values: BTreeMap<_, _> = lengths
        .iter()
        .enumerate()
        .map(|(index, length)| (format!("v{index:02}"), json!("a".repeat(*length))))
        .collect();
    assert_eq!(serde_json::to_vec(&values).unwrap().len(), 65_536);
    validate_settings(&values).unwrap();

    let fields = lengths
        .iter()
        .enumerate()
        .map(|(index, length)| {
            (
                format!("v{index:02}"),
                SceneSettingField::Text {
                    title: format!("Value {index}"),
                    default: "a".repeat(*length),
                    max_length: 4096,
                },
            )
        })
        .collect();
    let schema = SceneSettingsSchema {
        schema_version: 1,
        fields,
    };
    assert_eq!(schema.defaults().unwrap(), values);
    schema.validate_values(&values).unwrap();

    let mut oversized = values.clone();
    oversized.insert("v15".into(), json!("a".repeat(3952)));
    assert_eq!(serde_json::to_vec(&oversized).unwrap().len(), 65_537);
    assert!(validate_settings(&oversized).is_err());
    assert!(schema.validate_values(&oversized).is_err());

    oversized.insert("v15".into(), json!("a".repeat(3951)));
    schema.validate_values(&oversized).unwrap();
    validate_settings(&BTreeMap::from([(
        "label".into(),
        json!("中".repeat(4096)),
    )]))
    .unwrap();
    validate_settings(&BTreeMap::from([(
        "label".into(),
        json!("\u{1}".repeat(4096)),
    )]))
    .unwrap();

    // JSON.stringify emits 0.000001 where serde_json emits 1e-6.
    let mut numeric = values.clone();
    numeric.insert("n".into(), json!(0.000001));
    numeric.insert("v15".into(), json!("a".repeat(3939)));
    assert!(validate_settings(&numeric).is_err());
    numeric.insert("v15".into(), json!("a".repeat(3938)));
    validate_settings(&numeric).unwrap();

    // Integral TOML defaults are f64 in Rust but JSON.stringify emits 1, not 1.0.
    numeric.insert("n".into(), json!(1.0));
    numeric.insert("v15".into(), json!("a".repeat(3945)));
    validate_settings(&numeric).unwrap();
}

#[test]
fn settings_budget_uses_the_numbers_from_the_scene_request() {
    let text_fields: BTreeMap<_, _> = (0..15)
        .map(|index| (format!("v{index:02}"), "a".repeat(4096)))
        .collect();
    let text_fields = serde_json::to_string(&text_fields).unwrap();
    let request_with_budget = |number: &str, bytes: usize| {
        let prefix = format!(
            "{},\"amount\":{number},\"last\":\"",
            text_fields.strip_suffix('}').unwrap()
        );
        let values = format!("{prefix}{}\"}}", "a".repeat(bytes - prefix.len() - 2));
        assert_eq!(values.len(), bytes);
        format!(
            r#"{{"session_id":"scene-a","request_id":1,"snapshot_revision":4,"track_id":null,"command":{{"kind":"update_settings","expected_revision":0,"values":{values}}}}}"#
        )
    };

    let accepted = request_with_budget("1e-307", 65_536);
    assert!(SceneRequest::parse(accepted.as_bytes()).is_ok());

    let rejected = request_with_budget("1.0000000000000001e-307", 65_537);
    assert!(matches!(
        SceneRequest::parse(rejected.as_bytes()),
        Err(SceneRequestError::InvalidField("settings"))
    ));
}

#[test]
fn scene_ids_accept_the_full_512_character_boundary() {
    let mut snapshot = bootstrap();
    snapshot.scene_id = format!("test.scene:{}", "x".repeat(512 - "test.scene:".len()));
    snapshot.validate().unwrap();
    snapshot.scene_id.push('x');
    assert!(matches!(
        snapshot.validate(),
        Err(SceneRequestError::InvalidField("scene_id"))
    ));
}

#[test]
fn unicode_setting_defaults_and_updates_share_the_schema_character_limit() {
    for character in ["景", "🎵"] {
        let value = character.repeat(4096);
        let schema = SceneSettingsSchema {
            schema_version: 1,
            fields: [(
                "label".into(),
                SceneSettingField::Text {
                    title: "Label".into(),
                    default: value.clone(),
                    max_length: 4096,
                },
            )]
            .into(),
        };
        let mut snapshot = bootstrap();
        snapshot.settings.values = schema.defaults().unwrap();
        snapshot.validate().unwrap();
        request(json!({"kind":"update_settings","expected_revision":0,"values":{"label":value}}));
        let too_long = character.repeat(4097);
        snapshot
            .settings
            .values
            .insert("label".into(), json!(too_long));
        assert!(schema.validate_values(&snapshot.settings.values).is_err());
        assert!(snapshot.validate().is_err());
        let update = json!({"session_id":"scene-a","request_id":1,"snapshot_revision":4,"track_id":"library:track-1","command":{"kind":"update_settings","expected_revision":0,"values":{"label":too_long}}});
        assert!(SceneRequest::parse(&serde_json::to_vec(&update).unwrap()).is_err());
    }
}

#[test]
fn settings_require_complete_valid_snapshots_and_validate_each_field_kind() {
    let schema: SceneSettingsSchema = toml::from_str(
        r#"schema_version=1
[fields.enabled]
kind="boolean"
title="Enabled"
default=false
[fields.scale]
kind="number"
title="Scale"
default=1.0
minimum=0.5
maximum=2.0
[fields.label]
kind="text"
title="Label"
default="场景"
max_length=2
[fields.color]
kind="choice"
title="Color"
default="green"
options=[{value="green",title="Green"},{value="purple",title="Purple"}]
"#,
    )
    .unwrap();
    let defaults = schema.defaults().unwrap();
    schema.validate_values(&defaults).unwrap();
    for (field, value) in [
        ("enabled", json!("false")),
        ("scale", json!(2.01)),
        ("label", json!("三个字")),
        ("label", json!("\0")),
        ("color", json!("red")),
    ] {
        let mut values = defaults.clone();
        values.insert(field.into(), value);
        assert_eq!(schema.validate_values(&values).unwrap_err().field, field);
    }
    let mut incomplete = defaults.clone();
    incomplete.remove("label");
    assert!(schema.validate_values(&incomplete).is_err());
    for text in [
        "schema_version=1\n[fields.scale]\nkind='number'\ntitle='Scale'\ndefault=nan\nminimum=0\nmaximum=2\n",
        "schema_version=1\n[fields.label]\nkind='text'\ntitle='Label'\ndefault='abc'\nmax_length=2\n",
        "schema_version=1\n[fields.color]\nkind='choice'\ntitle='Color'\ndefault='green'\noptions=[{value='green',title='Green'},{value='green',title='Other'}]\n",
    ] {
        let invalid: SceneSettingsSchema = toml::from_str(text).unwrap();
        assert!(invalid.defaults().is_err());
    }
}

#[test]
fn uint32_fields_and_strict_objects_match_the_scene_wire_contract() {
    let detach = json!({"session_id":"scene-a","request_id":1,"snapshot_revision":4,"track_id":null,"command":{"kind":"detach"}});
    for field in ["request_id", "snapshot_revision"] {
        let mut boundary = detach.clone();
        boundary[field] = json!(4_294_967_295u64);
        SceneRequest::parse(&serde_json::to_vec(&boundary).unwrap()).unwrap();
        boundary[field] = json!(4_294_967_296u64);
        assert!(SceneRequest::parse(&serde_json::to_vec(&boundary).unwrap()).is_err());
    }
    for field in ["constructor", "toString", "__proto__"] {
        let mut extra = detach.clone();
        extra[field] = json!(1);
        assert!(SceneRequest::parse(&serde_json::to_vec(&extra).unwrap()).is_err());
    }
    let snapshot = serde_json::to_value(bootstrap()).unwrap();
    for path in [
        "/environment/revision",
        "/state/revision",
        "/state/lyrics/total_lines",
        "/state/queue/total_items",
        "/settings/revision",
    ] {
        let mut invalid = snapshot.clone();
        *invalid.pointer_mut(path).unwrap() = json!(4_294_967_296u64);
        assert!(
            serde_json::from_value::<SceneBootstrap>(invalid).is_err(),
            "{path}"
        );
    }
    for command in [
        json!({"kind":"ready","snapshot_revision":4_294_967_296u64}),
        json!({"kind":"update_settings","expected_revision":4_294_967_296u64,"values":{}}),
        json!({"kind":"read_lyrics","version":"v","offset":4_294_967_296u64,"limit":1}),
        json!({"kind":"read_queue","version":"v","offset":0,"limit":4_294_967_296u64}),
    ] {
        let mut invalid = detach.clone();
        invalid["command"] = command;
        assert!(SceneRequest::parse(&serde_json::to_vec(&invalid).unwrap()).is_err());
    }
    for field in ["revision", "offset", "total"] {
        let mut response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"lyrics","revision":4,"version":"v","offset":0,"total":0,"lines":[]}});
        response["result"][field] = json!(4_294_967_296u64);
        assert!(SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).is_err());
    }
}

#[test]
fn omitted_options_round_trip_as_null_for_scene_requests_state_and_documents() {
    let parsed = SceneRequest::parse(br#"{"session_id":"scene-a","request_id":1,"snapshot_revision":4,"command":{"kind":"detach"}}"#).unwrap();
    assert_eq!(
        serde_json::to_value(parsed).unwrap()["track_id"],
        json!(null)
    );
    let mut snapshot = serde_json::to_value(bootstrap()).unwrap();
    for field in ["album", "duration_ms", "cover_handle", "favorite"] {
        snapshot["state"]["track"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    snapshot["state"]["queue"]
        .as_object_mut()
        .unwrap()
        .remove("current_item_id");
    let parsed: SceneBootstrap = serde_json::from_value(snapshot.clone()).unwrap();
    parsed.validate().unwrap();
    let normalized = serde_json::to_value(parsed).unwrap();
    for field in ["album", "duration_ms", "cover_handle", "favorite"] {
        assert_eq!(normalized["state"]["track"][field], json!(null));
    }
    assert_eq!(normalized["state"]["queue"]["current_item_id"], json!(null));
    snapshot["state"].as_object_mut().unwrap().remove("track");
    let parsed: SceneBootstrap = serde_json::from_value(snapshot).unwrap();
    parsed.validate().unwrap();
    assert!(parsed.state.track.is_none());
    let response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"lyrics","revision":4,"version":"v","offset":0,"total":1,"lines":[{"id":"1","text":"歌词","words":[]}]}});
    let parsed = SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).unwrap();
    let normalized = serde_json::to_value(parsed).unwrap();
    for field in ["start_ms", "end_ms", "translation", "phonetic"] {
        assert_eq!(normalized["result"]["lines"][0][field], json!(null));
    }
}

#[test]
fn nullable_favorite_preserves_unknown_and_known_values_without_changing_capabilities() {
    for (favorite, expected) in [
        (json!(null), None),
        (json!(false), Some(false)),
        (json!(true), Some(true)),
    ] {
        let mut snapshot = serde_json::to_value(bootstrap()).unwrap();
        snapshot["state"]["track"]["favorite"] = favorite.clone();
        let parsed: SceneBootstrap = serde_json::from_value(snapshot.clone()).unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.state.track.as_ref().unwrap().favorite, expected);
        assert!(
            parsed
                .state
                .capabilities
                .contains(&ScenePlaybackAction::ToggleFavorite)
        );
        let response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"queue","revision":4,"version":"v","offset":0,"total":1,"items":[{"item_id":"1","track":snapshot["state"]["track"]}]}});
        let response = SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).unwrap();
        assert_eq!(
            serde_json::to_value(response).unwrap()["result"]["items"][0]["track"]["favorite"],
            favorite
        );
        snapshot["state"]["capabilities"] = json!([]);
        let event =
            json!({"session_id":"scene-a","event":{"kind":"state","state":snapshot["state"]}});
        let event = SceneEvent::parse(&serde_json::to_vec(&event).unwrap()).unwrap();
        let SceneEventData::State { state } = event.event else {
            panic!("expected state")
        };
        assert_eq!(state.track.as_ref().unwrap().favorite, expected);
        assert!(state.capabilities.is_empty());
    }
    let mut snapshot = serde_json::to_value(bootstrap()).unwrap();
    snapshot["state"]["track"]["favorite"] = json!("unknown");
    assert!(serde_json::from_value::<SceneBootstrap>(snapshot).is_err());
}

#[test]
fn metadata_uses_utf8_bytes_while_identifiers_use_unicode_scalars() {
    for character in ["中", "🎵"] {
        for (field, maximum) in [("title", 16384), ("artists", 4096), ("album", 16384)] {
            let text = character.repeat(maximum / character.len())
                + &"a".repeat(maximum % character.len());
            let mut snapshot = serde_json::to_value(bootstrap()).unwrap();
            snapshot["state"]["track"][field] = if field == "artists" {
                json!([text])
            } else {
                json!(text)
            };
            serde_json::from_value::<SceneBootstrap>(snapshot.clone())
                .unwrap()
                .validate()
                .unwrap();
            snapshot["state"]["track"][field] = if field == "artists" {
                json!([text + "a"])
            } else {
                json!(text + "a")
            };
            assert!(
                serde_json::from_value::<SceneBootstrap>(snapshot)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for field in ["text", "translation", "phonetic", "word"] {
            let maximum = if field == "word" { 4096 } else { 32768 };
            let text = character.repeat(maximum / character.len())
                + &"a".repeat(maximum % character.len());
            let mut response = json!({"session_id":"scene-a","request_id":1,"result":{"kind":"lyrics","revision":4,"version":"v","offset":0,"total":1,"lines":[{"id":"1","text":"","words":[{"start_ms":0,"end_ms":1,"text":""}]}]}});
            let line = &mut response["result"]["lines"][0];
            if field == "word" {
                line["words"][0]["text"] = json!(text);
            } else {
                line[field] = json!(text);
            }
            SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).unwrap();
            let line = &mut response["result"]["lines"][0];
            if field == "word" {
                line["words"][0]["text"] = json!(text + "a");
            } else {
                line[field] = json!(text + "a");
            }
            assert!(SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).is_err());
        }
    }
    let mut snapshot = bootstrap();
    snapshot.session_id = "🎵".repeat(128);
    snapshot.validate().unwrap();
    snapshot.session_id.push('🎵');
    assert!(snapshot.validate().is_err());
}

#[test]
fn scene_strings_reject_unpaired_surrogates_and_c1_resource_controls() {
    let invalid = br#"{"session_id":"s","request_id":1,"snapshot_revision":4,"command":{"kind":"update_settings","expected_revision":0,"values":{"label":"\ud800"}}}"#;
    assert!(SceneRequest::parse(invalid).is_err());
    for code in [0x7fu8, 0x80, 0x85, 0x9f] {
        let response = json!({"session_id":"s","request_id":1,"result":{"kind":"resource","handle":"cover","source":format!("asset:/x{}", char::from(code))}});
        assert!(SceneResponse::parse(&serde_json::to_vec(&response).unwrap()).is_err());
    }
}

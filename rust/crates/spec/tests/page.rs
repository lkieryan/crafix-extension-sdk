use extension_core::page::{MAX_PAGE_MESSAGE_BYTES, PageRequest, PageRequestError};

#[test]
fn host_request_parser_rejects_invalid_identifiers_limits_and_shapes() {
    let valid = serde_json::json!({"page_id":"page-a", "request_id":1, "command":{"kind":"commit", "expected_revision":"rev-2", "draft":{"display_name":"Source", "enabled":true, "public_config":{"url":"https://example.invalid"}}}});
    assert!(PageRequest::parse(&serde_json::to_vec(&valid).unwrap()).is_ok());
    for (field, value) in [
        ("page_id", serde_json::json!("")),
        ("request_id", serde_json::json!(0)),
        ("request_id", serde_json::json!(-1)),
    ] {
        let mut invalid = valid.clone();
        invalid[field] = value;
        assert!(PageRequest::parse(&serde_json::to_vec(&invalid).unwrap()).is_err());
    }
    let mut invalid = valid.clone();
    invalid["command"]["expected_revision"] = "".into();
    assert!(PageRequest::parse(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let mut invalid = valid;
    invalid["command"]["target_instance_id"] = "foreign".into();
    assert!(PageRequest::parse(&serde_json::to_vec(&invalid).unwrap()).is_err());
    assert!(matches!(
        PageRequest::parse(&vec![b' '; MAX_PAGE_MESSAGE_BYTES + 1]),
        Err(PageRequestError::TooLarge)
    ));
}

#[test]
fn action_ids_are_unique_within_a_publication() {
    let action = serde_json::json!({"id":"save", "label":"Save", "enabled":true, "primary":true});
    let request = serde_json::json!({"page_id":"page-a", "request_id":1, "command":{"kind":"set_actions", "actions_revision":1, "actions":[action.clone(), action]}});
    assert!(PageRequest::parse(&serde_json::to_vec(&request).unwrap()).is_err());
}

#[test]
fn toolbar_actions_round_trip_with_or_without_an_icon_and_require_a_label() {
    use serde_json::{json, to_value};
    let parse = |action| {
        let request = json!({"page_id":"editor", "request_id":1, "command":{
            "kind":"set_actions", "actions_revision":1, "actions":[action]
        }});
        PageRequest::parse(request.to_string().as_bytes())
    };
    let text = json!({"id":"submit", "label":"Verify account", "enabled":false, "primary":true});
    for icon in [None, Some("key"), Some("check")] {
        let mut action = text.clone();
        if let Some(icon) = icon {
            action["icon"] = icon.into();
        }
        let request = to_value(parse(action.clone()).unwrap()).unwrap();
        assert_eq!(request["command"]["actions"][0], action);
    }
    let mut invalid = text;
    invalid["icon"] = "unknown".into();
    assert!(parse(invalid.clone()).is_err());
    invalid["icon"] = "key".into();
    invalid["label"] = "".into();
    assert!(parse(invalid).is_err());
}

#[test]
fn authorization_accepts_a_public_draft_and_submission_accepts_only_step_input() {
    use serde_json::{json, to_vec};
    let parse = |cmd| PageRequest::parse(&to_vec(&json!({"page_id":"editor", "request_id":2, "command":cmd})).unwrap());
    let draft = json!({"display_name":"Music", "enabled":true, "public_config":{"username":"listener"}});
    for kind in ["authorize", "commit"] {
        assert!(parse(json!({"kind":kind, "expected_revision":"r1", "draft":draft})).is_ok());
        for invalid in [json!([]), json!(null), json!("config")] {
            let mut invalid_draft = draft.clone();
            invalid_draft["public_config"] = invalid;
            assert!(parse(json!({"kind":kind, "expected_revision":"r1", "draft":invalid_draft})).is_err());
        }
    }
    assert!(parse(json!({"kind":"submit", "expected_revision":"r2", "input":{"password":"example"}})).is_ok());
    assert!(parse(json!({"kind":"submit", "expected_revision":"r2", "draft":draft, "input":{}})).is_err());
    assert!(parse(json!({"kind":"authorize", "expected_revision":"r1", "input":{}})).is_err());
}

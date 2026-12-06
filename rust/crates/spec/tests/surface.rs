use extension_core::{
    page::{CloseReason, MAX_PAGE_MESSAGE_BYTES, PageRequestError},
    surface::{
        UiSurfaceCommand, UiSurfaceEvent, UiSurfaceEventData, UiSurfaceRequest, UiSurfaceResponse,
        UiSurfaceResult,
    },
};
use serde_json::json;

#[test]
fn surface_requests_accept_only_environment_lifecycle_operations() {
    for kind in ["refresh", "detach", "request_close"] {
        let request = json!({"page_id":"surface-a", "request_id":1, "command":{"kind":kind}});
        let parsed = UiSurfaceRequest::parse(request.to_string().as_bytes()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), request);
    }
    for command in [
        json!({"kind":"commit", "expected_revision":"r1", "draft":{}}),
        json!({"kind":"invoke", "name":"host.command", "arguments":{}}),
        json!({"kind":"set_actions", "actions_revision":1, "actions":[]}),
        json!({"kind":"refresh", "configuration":{}}),
    ] {
        let request = json!({"page_id":"surface-a", "request_id":1, "command":command});
        assert!(UiSurfaceRequest::parse(request.to_string().as_bytes()).is_err());
    }
}

#[test]
fn surface_parser_enforces_identifiers_shape_and_message_budget() {
    let valid = json!({"page_id":"surface-a", "request_id":1, "command":{"kind":"refresh"}});
    for (field, value) in [
        ("page_id", json!("")),
        ("page_id", json!("x".repeat(129))),
        ("request_id", json!(0)),
        ("request_id", json!(-1)),
        ("configuration", json!({})),
    ] {
        let mut request = valid.clone();
        request[field] = value;
        assert!(UiSurfaceRequest::parse(request.to_string().as_bytes()).is_err());
    }
    assert!(matches!(
        UiSurfaceRequest::parse(&vec![b' '; MAX_PAGE_MESSAGE_BYTES + 1]),
        Err(PageRequestError::TooLarge)
    ));
    let request = UiSurfaceRequest::parse(valid.to_string().as_bytes()).unwrap();
    assert_eq!(request.command, UiSurfaceCommand::Refresh {});
}

#[test]
fn surface_close_messages_reuse_page_close_reasons_without_configuration() {
    let response = UiSurfaceResponse {
        page_id: "surface-a".into(),
        request_id: 2,
        result: UiSurfaceResult::Closed {
            reason: CloseReason::Revoked,
        },
    };
    assert_eq!(
        serde_json::to_value(response).unwrap(),
        json!({
            "page_id":"surface-a", "request_id":2, "result":{"kind":"closed", "reason":"revoked"}
        })
    );
    let event = UiSurfaceEvent {
        page_id: "surface-a".into(),
        event: UiSurfaceEventData::Closed {
            reason: CloseReason::Replaced,
        },
    };
    assert_eq!(
        serde_json::to_value(event).unwrap(),
        json!({
            "page_id":"surface-a", "event":{"kind":"closed", "reason":"replaced"}
        })
    );
    assert!(
        serde_json::from_value::<UiSurfaceResponse>(json!({
            "page_id":"surface-a", "request_id":2, "result":{"kind":"state", "state":{}}
        }))
        .is_err()
    );
    assert!(
        serde_json::from_value::<UiSurfaceResponse>(json!({
            "page_id":"surface-a", "request_id":2, "result":{"kind":"accepted", "configuration":{}}
        }))
        .is_err()
    );
}

#![cfg(test)]

use copilot_sdk::rpc::{
    SandboxConfigSource, SandboxResetSessionChoicesOptions, SandboxResetSessionChoicesRequest,
    SandboxSessionChoice, SandboxSessionState, SandboxSessionStateDetails,
    SessionSandboxGetStateResult, SessionSandboxGetStateResultDetails,
    SessionSandboxResetSessionChoicesOptions, SessionSandboxResetSessionChoicesParams,
    SessionSandboxResetSessionChoicesResult, SessionSandboxResetSessionChoicesResultDetails,
};
use copilot_sdk::session_events::{
    SessionEventData, SessionSandboxStateChangedData, SessionSandboxStateChangedDataDetails,
    TypedSessionEvent,
};
use copilot_sdk::{Error, SandboxChoiceEvent, SessionEvent, session::Session};
use serde_json::json;

#[test]
fn legacy_reset_literals_still_send_an_unconditional_request() -> Result<(), serde_json::Error> {
    let expected = json!({"config": {"enabled": false}, "configSource": "user_disabled"});
    let params = SessionSandboxResetSessionChoicesParams {
        config: json!({"enabled": false}),
        config_source: SandboxConfigSource::UserDisabled,
    };
    assert_eq!(serde_json::to_value(params)?, expected);
    let SandboxResetSessionChoicesRequest {
        config,
        config_source,
    } = SandboxResetSessionChoicesRequest {
        config: json!({"enabled": false}),
        config_source: SandboxConfigSource::UserDisabled,
    };
    assert_eq!(
        serde_json::to_value(SandboxResetSessionChoicesRequest {
            config,
            config_source,
        })?,
        expected,
    );
    Ok(())
}

#[test]
fn sandbox_choice_projection_accepts_other_and_program_owned_events()
-> Result<(), serde_json::Error> {
    for (event_type, mut data) in [
        ("session.idle", json!({"aborted": false})),
        (
            "tool.execution_start",
            json!({"toolCallId": "child-1", "toolName": "view"}),
        ),
        (
            "tool.execution_complete",
            json!({"toolCallId": "child-1", "success": true}),
        ),
        (
            "permission.requested",
            json!({
                "requestId": "permission-1",
                "permissionRequest": {"kind": "read", "path": "fixture.rs", "intention": "inspect"},
            }),
        ),
    ] {
        let program_owned = event_type != "session.idle";
        if program_owned {
            data["programToolCallId"] = json!("program-root");
        }
        let wire = json!({
            "id": "event",
            "timestamp": "2026-01-01T00:00:00Z",
            "parentId": "previous-event",
            "type": event_type,
            "data": data,
        });
        let event: SandboxChoiceEvent = serde_json::from_value(wire.clone())?;
        assert_eq!(event.choice_revision(), None);
        assert_eq!(
            event.program_tool_call_id(),
            program_owned.then_some("program-root"),
            "{event_type}"
        );
        assert_eq!(serde_json::to_value(event)?, wire, "{event_type}");
    }
    Ok(())
}
#[test]
fn conditional_reset_options_send_the_choice_on_the_same_request() -> Result<(), serde_json::Error>
{
    let choice = SandboxSessionChoice {
        incarnation: 7,
        revision: 3,
    };
    let typed = SessionSandboxResetSessionChoicesOptions::new(
        json!({"enabled": false}),
        SandboxConfigSource::UserDisabled,
    )
    .expected_choice(choice.clone());
    let raw = SandboxResetSessionChoicesOptions::new(
        json!({"enabled": false}),
        SandboxConfigSource::UserDisabled,
    )
    .expected_choice(choice);
    let expected = json!({
        "config": {"enabled": false},
        "configSource": "user_disabled",
        "expectedChoice": {"incarnation": 7, "revision": 3},
    });
    assert_eq!(serde_json::to_value(typed)?, expected);
    assert_eq!(serde_json::to_value(raw)?, expected);
    let unfenced = SessionSandboxResetSessionChoicesOptions::new(
        json!({"enabled": false}),
        SandboxConfigSource::UserDisabled,
    );
    assert_eq!(
        serde_json::to_value(unfenced)?,
        json!({"config": {"enabled": false}, "configSource": "user_disabled"}),
    );
    Ok(())
}

async fn _reset_entry_points_compile(
    session: &Session,
    params: SessionSandboxResetSessionChoicesParams,
    options: SessionSandboxResetSessionChoicesOptions,
) -> Result<(), Error> {
    let _: SandboxSessionState = session
        .rpc()
        .sandbox()
        .reset_session_choices(params.clone())
        .await?;
    let _: SandboxSessionStateDetails = session
        .rpc()
        .sandbox()
        .reset_session_choices_with_options(options)
        .await?;
    let _: SandboxSessionState = session.rpc().sandbox().get_state().await?;
    let _: SandboxSessionStateDetails = session.rpc().sandbox().get_state_details().await?;
    let _: SandboxSessionStateDetails = session
        .rpc()
        .sandbox()
        .reset_session_choices_details(params)
        .await?;
    Ok(())
}

macro_rules! released_state_consumer {
    ($consumer:ident, $state:ident) => {
        fn $consumer(value: $state) -> $state {
            let $state {
                auto_approve_bypass,
                config,
                config_source,
                disabled_for_session,
                incarnation,
                revision,
                session_override,
            } = value;
            $state {
                auto_approve_bypass,
                config,
                config_source,
                disabled_for_session,
                incarnation,
                revision,
                session_override,
            }
        }
    };
}

released_state_consumer!(consume_state, SandboxSessionState);
released_state_consumer!(consume_get_result, SessionSandboxGetStateResult);
released_state_consumer!(
    consume_reset_result,
    SessionSandboxResetSessionChoicesResult
);
released_state_consumer!(consume_event, SessionSandboxStateChangedData);

#[test]
fn published_state_shapes_and_expanded_choice_fields_remain_available()
-> Result<(), serde_json::Error> {
    let legacy = json!({
        "autoApproveBypass": false,
        "config": {"enabled": true},
        "configSource": "session_flag",
        "disabledForSession": false,
        "incarnation": 7,
        "revision": 12,
        "sessionOverride": true,
    });
    let mut expanded = legacy.clone();
    expanded["choiceRevision"] = json!(9);
    for (wire, choice_revision) in [(expanded, Some(9)), (legacy.clone(), None)] {
        macro_rules! check_projection {
            ($consumer:ident, $details:ty) => {{
                assert_eq!(
                    serde_json::to_value($consumer(serde_json::from_value(wire.clone())?))?,
                    legacy,
                );
                let details: $details = serde_json::from_value(wire.clone())?;
                assert_eq!(details.choice_revision, choice_revision);
                assert_eq!(details.revision, 12);
                assert_eq!(serde_json::to_value(details)?, wire);
            }};
        }
        check_projection!(consume_state, SandboxSessionStateDetails);
        check_projection!(consume_get_result, SessionSandboxGetStateResultDetails);
        check_projection!(
            consume_reset_result,
            SessionSandboxResetSessionChoicesResultDetails
        );
        check_projection!(consume_event, SessionSandboxStateChangedDataDetails);
        let event_wire = json!({
            "id": "sandbox-event",
            "timestamp": "2026-01-01T00:00:00Z",
            "parentId": null,
            "type": "session.sandbox_state_changed",
            "data": wire,
        });
        let legacy_typed: TypedSessionEvent = serde_json::from_value(event_wire.clone())?;
        assert!(
            serde_json::to_value(legacy_typed)?["data"]
                .get("choiceRevision")
                .is_none()
        );
        let typed: SandboxChoiceEvent = serde_json::from_value(event_wire.clone())?;
        assert_eq!(typed.choice_revision(), choice_revision);
        assert!(matches!(
            &typed.event().payload,
            SessionEventData::SessionSandboxStateChanged(state) if state.revision == 12
        ));
        assert_eq!(serde_json::to_value(typed)?, event_wire);

        let event: SessionEvent = serde_json::from_value(event_wire)?;
        let state: SessionSandboxStateChangedDataDetails = serde_json::from_value(event.data)?;
        assert_eq!(state.choice_revision, choice_revision);
        assert_eq!(state.revision, 12);
        assert_eq!(serde_json::to_value(state)?, wire);
    }
    Ok(())
}

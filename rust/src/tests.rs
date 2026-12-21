/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

#![cfg(test)]

use super::*;
use crate::entra::{EntraTokenProviderArgs, EntraTokenProviderContext, EntraTokenProviderResult};

#[cfg(unix)]
mod process_lifecycle;

#[test]
fn spawned_tcp_host_selects_the_last_explicit_bind_host() {
    for (args, expected) in [
        (vec![], "127.0.0.1"),
        (vec!["--host", "::1"], "::1"),
        (vec!["--host=127.0.0.1", "--host", "::1"], "::1"),
        (vec!["--host", "127.0.0.1", "--host=::1"], "::1"),
        (vec!["--host", "0.0.0.0"], "127.0.0.1"),
        (vec!["--host=::"], "::1"),
        (vec!["--host=0:0:0:0:0:0:0:0"], "::1"),
        (vec!["--host=bind.example.invalid"], "bind.example.invalid"),
    ] {
        let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
        assert_eq!(spawned_tcp_host(&args), expected, "args: {args:?}");
    }
}

#[tokio::test]
async fn foreground_callback_context_rejects_only_its_own_nested_selection() {
    let directory = tempfile::tempdir().unwrap();
    let (client_stream, server_stream) = tokio::io::duplex(8192);
    let (client_read, client_write) = tokio::io::split(client_stream);
    let (server_read, server_write) = tokio::io::split(server_stream);
    let client = Client::from_streams(
        crate::ClientMode::CodingAgent,
        client_read,
        client_write,
        directory.path().to_owned(),
    )
    .unwrap();
    let (notifications, _) = mpsc::unbounded_channel();
    let (requests, mut unhandled) = mpsc::unbounded_channel();
    let server = Arc::new(jsonrpc::JsonRpcClient::new(
        server_write,
        server_read,
        notifications,
        requests,
    ));
    server
        .register_request_handler(
            "session.setForeground",
            Arc::new(|_| Box::pin(async { Ok(serde_json::json!({ "success": true })) })),
        )
        .unwrap();
    let release = Arc::new(tokio::sync::Semaphore::new(0));
    let gate = Arc::clone(&release);
    let (entered, mut scoped_clients) = mpsc::unbounded_channel();
    client
        .register_request_handler("runtimeHost.foregroundSessionChange", move |_, client| {
            let entered = entered.clone();
            let gate = Arc::clone(&gate);
            async move {
                let id = SessionId::from("nested");
                let typed = client.set_foreground_session_id(&id).await.unwrap_err();
                let raw = client
                    .call(
                        "session.setForeground",
                        Some(serde_json::json!({ "sessionId": id })),
                    )
                    .await
                    .unwrap_err();
                let immediate = client
                    .begin_call(
                        "session.setForeground",
                        Some(serde_json::json!({ "sessionId": id })),
                    )
                    .err()
                    .expect("immediate submission must reject nested selection");
                let task_client = client.clone();
                let spawned =
                    tokio::spawn(async move { task_client.set_foreground_session_id(&id).await })
                        .await
                        .unwrap()
                        .unwrap_err();
                for error in [typed, raw, immediate, spawned] {
                    assert!(
                        error.to_string().contains("pending foreground callback"),
                        "{error}"
                    );
                }
                entered.send(client).unwrap();
                gate.acquire_owned().await.unwrap().forget();
                Ok(serde_json::json!({ "success": true }))
            }
        })
        .unwrap();
    let callback_server = Arc::clone(&server);
    let mut callback = tokio::spawn(async move {
        callback_server
            .send_request("runtimeHost.foregroundSessionChange", None)
            .await
    });
    let result = tokio::time::timeout(Duration::from_secs(5), async {
        let scoped = tokio::select! {
            scoped = scoped_clients.recv() => scoped.unwrap(),
            result = &mut callback => panic!("callback ended before its admission checks: {result:?}"),
            request = unhandled.recv() => panic!("unhandled fixture request: {request:?}"),
        };
        client
            .set_foreground_session_id(&SessionId::from("independent"))
            .await
            .unwrap();
        release.add_permits(1);
        assert!(callback.await.unwrap().unwrap().error.is_none());
        scoped
            .set_foreground_session_id(&SessionId::from("after-callback"))
            .await
            .unwrap();
    })
    .await;
    release.add_permits(1);
    client.force_stop();
    server.force_close();
    result.expect("callback context must not block independent SDK work");
}

#[test]
fn session_not_found_rpc_errors_preserve_the_requested_id() {
    let session_id = SessionId::new("missing-session");
    let file_error = format!("Session file not found for {session_id}");
    for (case, message) in [
        ("legacy wording", format!("Session not found: {session_id}")),
        (
            "sessions.delete wrapper",
            format!("Request sessions.delete failed with message: {file_error}"),
        ),
        ("bare missing-file error", file_error),
    ] {
        let error = Client::call_error(
            JsonRpcError {
                code: -32603,
                message,
                data: None,
            },
            Some(session_id.clone()),
            false,
        );
        assert!(
            matches!(error.kind(), ErrorKind::Session(SessionErrorKind::NotFound(id)) if id == session_id),
            "{case}: expected NotFound with the requested session ID"
        );
    }
}

#[test]
fn session_not_found_text_does_not_reclassify_unrelated_rpc_errors() {
    for (message, preserve_error_text) in [
        ("Cannot write settings in /repos/Session not found", true),
        ("Session file not found for repository settings path", true),
        (
            "Request session.delete failed with message: Cannot read /worktrees/Session file not found for project",
            false,
        ),
    ] {
        let error = Client::call_error(
            JsonRpcError {
                code: -32603,
                message: message.to_string(),
                data: None,
            },
            None,
            preserve_error_text,
        );
        assert_eq!(error.kind(), &ErrorKind::Rpc { code: -32603 }, "{message}");
    }
}

#[tokio::test]
async fn startup_resolution_errors_preserve_user_supplied_names() {
    let (_temp, client, server) = entra_transport(types::EntraAuthOptions::new("host-client"));
    let cases = [
        (
            "providers.resolveContext",
            r#"Provider "Session not found" uses a stored API key, but secure storage has no key for it"#,
        ),
        (
            "models.resolveStartupConfiguration",
            r#"Model "Session not found" is not available."#,
        ),
        (
            "models.resolveHeadlessConfiguration",
            r#"Model "Session not found" does not support reasoning effort "high"."#,
        ),
    ];
    for (method, message) in cases {
        server
            .register_request_handler(
                method,
                Arc::new(move |_| {
                    Box::pin(async move {
                        Err(Error::from_rpc(
                            -32603,
                            format!("Request {method} failed with message: {message}"),
                            None,
                        ))
                    })
                }),
            )
            .unwrap();
    }
    let mut errors = Vec::new();
    for (method, message) in cases {
        errors.push((message, client.call(method, None).await.unwrap_err()));
        errors.push((
            message,
            client.begin_call(method, None).unwrap().await.unwrap_err(),
        ));
        errors.push((
            message,
            client
                .call_typed::<serde_json::Value>(method, None)
                .await
                .unwrap_err(),
        ));
    }
    client.force_stop();
    server.force_close();
    for (message, error) in errors {
        assert_eq!(error.kind(), &ErrorKind::Rpc { code: -32603 }, "{error}");
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn ui_elicitation_preserves_mcp_extension_wire_fields() {
    use crate::generated::api_types::UIElicitationPrompt;

    for mut request in [
        serde_json::json!({
            "mode": "form",
            "message": "Choose a destination",
            "requestedSchema": {"type": "object", "properties": {}}
        }),
        serde_json::json!({
            "mode": "url",
            "message": "Authorize the destination",
            "elicitationId": "request-1",
            "url": "https://example.com/authorize"
        }),
    ] {
        request["customExtension"] = serde_json::json!({"routing": "preserved", "values": [1, 2]});
        let prompt: UIElicitationPrompt = serde_json::from_value(request.clone()).unwrap();
        assert_eq!(serde_json::to_value(prompt).unwrap(), request);
    }
}

#[cfg(feature = "runtime")]
#[tokio::test]
async fn stderr_stream_logs_unterminated_output_before_eof_in_bounded_chunks() {
    use tokio::io::AsyncWriteExt;

    let (mut writer, reader) = tokio::io::duplex(16 * 1024);
    let (sent, mut received) = mpsc::unbounded_channel();
    let drain = tokio::spawn(async move {
        Client::drain_stderr_stream(reader, |line| sent.send(line.to_owned()).unwrap()).await
    });
    let output = "x".repeat(12 * 1024);
    writer.write_all(output.as_bytes()).await.unwrap();
    let observed = tokio::time::timeout(Duration::from_secs(5), async {
        let mut logged = String::new();
        while logged.len() < output.len() {
            let chunk = received.recv().await.expect("stderr reader stopped");
            assert!(
                chunk.len() <= 4096,
                "oversized stderr chunk: {}",
                chunk.len()
            );
            logged.push_str(&chunk);
        }
        logged
    })
    .await;
    drop(writer);
    drain.await.unwrap().unwrap();
    assert_eq!(
        observed.expect("stderr must be logged before EOF without a newline"),
        output
    );
}

#[cfg(feature = "runtime")]
#[tokio::test]
async fn stderr_stream_preserves_lines_and_split_utf8() {
    let output = format!("first\r\n\n{}\u{1f600}tail", "x".repeat(4095));
    let mut logged = Vec::new();
    Client::drain_stderr_stream(output.as_bytes(), |line| logged.push(line.to_owned()))
        .await
        .unwrap();
    assert_eq!(&logged[..2], &["first", ""]);
    assert_eq!(
        logged[2..].concat(),
        format!("{}\u{1f600}tail", "x".repeat(4095))
    );
}

#[cfg(all(unix, feature = "runtime"))]
#[tokio::test]
async fn tcp_startup_drains_stderr_before_port_announcement() {
    let temp = tempfile::tempdir().unwrap();
    let options = StartupOptions::default();
    let process = SpawnedProcessOptions::new().with_args([
        "-c",
        r#"i=0
while [ "$i" -lt 1024 ]; do
    printf '%01024d\n' 0 >&2
    i=$((i + 1))
done
printf 'listening on port 12345\n'
exec sleep 60"#,
        "--",
    ]);
    let (mut process, port, _, _) =
        Client::spawn_tcp(Path::new("/bin/sh"), &options, &process, temp.path(), 0)
            .await
            .expect("startup must drain stderr before waiting for the port");
    process.terminate_tree().unwrap();
    process.child.wait().await.unwrap();
    assert_eq!(port, 12345);
}

fn entra_transport(
    options: types::EntraAuthOptions,
) -> (tempfile::TempDir, Client, Arc<jsonrpc::JsonRpcClient>) {
    let temp = tempfile::tempdir().unwrap();
    let (client_stream, server_stream) = tokio::io::duplex(8192);
    let (client_read, client_write) = tokio::io::split(client_stream);
    let (server_read, server_write) = tokio::io::split(server_stream);
    let client = Client::from_streams_with_entra_options(
        crate::ClientMode::CodingAgent,
        client_read,
        client_write,
        temp.path().to_owned(),
        Some(options),
    )
    .unwrap();
    let (notifications, _) = mpsc::unbounded_channel();
    let (requests, _) = tokio::sync::mpsc::unbounded_channel();
    let server = Arc::new(jsonrpc::JsonRpcClient::new(
        server_write,
        server_read,
        notifications,
        requests,
    ));
    (temp, client, server)
}

fn entra_identity_request() -> serde_json::Value {
    serde_json::json!({
        "request": {
            "kind": "identity", "clientId": "host-client", "reason": "signIn",
        }
    })
}

#[tokio::test]
async fn notification_handlers_preserve_order_without_blocking_sdk_requests() {
    let (_temp, client, server) = entra_transport(types::EntraAuthOptions::new("host-client"));
    server
        .register_request_handler(
            "notification.read",
            Arc::new(|params| Box::pin(async move { Ok(params) })),
        )
        .unwrap();
    let (observed, mut results) = mpsc::unbounded_channel();
    client
        .register_notification_handler("runtimeHost.stateChanged", move |params, client| {
            let observed = observed.clone();
            async move {
                let result = client
                    .inner
                    .rpc
                    .send_request("notification.read", Some(params))
                    .await
                    .unwrap();
                observed.send(result.result.unwrap()).unwrap();
            }
        })
        .unwrap();
    assert!(
        client
            .register_notification_handler("runtimeHost.stateChanged", |_, _| async {})
            .is_err()
    );
    let result = tokio::time::timeout(Duration::from_secs(5), async {
        for value in [1, 2] {
            server
                .write(&serde_json::json!({
                    "jsonrpc": "2.0",
                    "method": "runtimeHost.stateChanged",
                    "params": {"value": value},
                }))
                .await
                .unwrap();
        }
        assert_eq!(
            results.recv().await.unwrap(),
            serde_json::json!({"value": 1})
        );
        assert_eq!(
            results.recv().await.unwrap(),
            serde_json::json!({"value": 2})
        );
    })
    .await;
    client.force_stop();
    server.force_close();
    result.expect("notification handlers must permit requests on the same connection");
}

#[tokio::test]
async fn configured_host_requires_an_explicit_startup_acknowledgement() {
    for acknowledgement in [None, Some(false), Some(true)] {
        let (_temp, client, server) = entra_transport(types::EntraAuthOptions::new("host-client"));
        server
            .register_request_handler(
                "connect",
                Arc::new(move |_| {
                    Box::pin(async move {
                        let mut response = serde_json::json!({
                            "ok": true, "protocolVersion": 4, "version": "test",
                        });
                        if let Some(value) = acknowledgement {
                            response["runtimeHostConfiguration"] = value.into();
                        }
                        Ok(response)
                    })
                }),
            )
            .unwrap();
        let result = client
            .verify_protocol_version_with_host_configuration(true)
            .await;
        client.force_stop();
        server.force_close();
        if acknowledgement == Some(true) {
            result.unwrap();
        } else {
            let error = result.unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("does not support SDK host configuration"),
                "{error}"
            );
        }
    }
}

#[tokio::test]
async fn custom_streams_route_entra_callbacks_without_a_session() {
    let (_temp, client, server) = entra_transport(
        types::EntraAuthOptions::new("host-client").with_token_provider(
            |_: EntraTokenProviderArgs, _: EntraTokenProviderContext| async {
                Ok(EntraTokenProviderResult::Identity {
                    account_id: "host-account".to_owned(),
                    username: None,
                    tenant_id: "resource-tenant".to_owned(),
                })
            },
        ),
    );
    server
        .register_request_handler(
            "connect",
            Arc::new(|params| {
                assert_eq!(params["entraTokenProvider"], true);
                Box::pin(async {
                    Ok(serde_json::json!({
                        "ok": true, "protocolVersion": 4, "version": "test",
                        "entraTokenProvider": true,
                    }))
                })
            }),
        )
        .unwrap();
    let result = tokio::time::timeout(Duration::from_secs(5), async {
        client.verify_protocol_version().await.unwrap();
        server
            .send_request(entra::ACQUIRE_METHOD, Some(entra_identity_request()))
            .await
    })
    .await;
    client.force_stop();
    server.force_close();
    let response = result.unwrap().unwrap();
    assert!(response.error.is_none());
    assert_eq!(
        response.result.unwrap(),
        serde_json::json!({
            "kind": "identity",
            "accountId": "host-account",
            "tenantId": "resource-tenant",
        }),
    );
}

#[tokio::test]
async fn pending_entra_acquisition_does_not_keep_the_client_alive() {
    let (entered, mut started) = tokio::sync::mpsc::unbounded_channel();
    let (_temp, client, server) = entra_transport(
        types::EntraAuthOptions::new("host-client").with_token_provider(
            move |_: EntraTokenProviderArgs, context: EntraTokenProviderContext| {
                let entered = entered.clone();
                async move {
                    entered.send(context.cancellation()).unwrap();
                    std::future::pending::<Result<EntraTokenProviderResult>>().await
                }
            },
        ),
    );
    client.inner.router.ensure_started(&client.inner);
    let peer = server.clone();
    let request = tokio::spawn(async move {
        peer.send_request(entra::ACQUIRE_METHOD, Some(entra_identity_request()))
            .await
    });
    let cancellation = tokio::time::timeout(Duration::from_secs(5), started.recv())
        .await
        .unwrap()
        .unwrap();
    let inner = Arc::downgrade(&client.inner);
    drop(client);
    let cancelled = tokio::time::timeout(Duration::from_secs(5), cancellation.cancelled()).await;
    if let Some(retained) = inner.upgrade() {
        Client::from_inner(retained).force_stop();
    }
    server.force_close();
    assert!(request.await.unwrap().is_err());
    assert!(
        cancelled.is_ok(),
        "dropping the client must cancel acquisition"
    );
    assert!(inner.upgrade().is_none());
}

#[tokio::test]
async fn entra_router_observes_an_inference_dispatcher_installed_later() {
    use crate::copilot_request_handler::*;

    struct NoNetwork;
    #[async_trait::async_trait]
    impl CopilotRequestHandler for NoNetwork {
        async fn send_request(
            &self,
            _: CopilotHttpRequest,
            _: &CopilotRequestContext,
        ) -> std::result::Result<CopilotHttpResponse, CopilotRequestError> {
            panic!("this routing test must not issue HTTP requests");
        }

        async fn open_websocket(
            &self,
            _: &CopilotRequestContext,
            _: CopilotWebSocketResponse,
        ) -> std::result::Result<Box<dyn CopilotWebSocketHandler>, CopilotRequestError> {
            panic!("this routing test must not open WebSockets");
        }
    }

    let (_temp, client, server) = entra_transport(
        types::EntraAuthOptions::new("host-client").with_token_provider(
            |_: EntraTokenProviderArgs, _: EntraTokenProviderContext| async {
                Ok(EntraTokenProviderResult::Unavailable)
            },
        ),
    );
    let dispatcher = Arc::new(CopilotRequestDispatcher::new(Arc::new(NoNetwork)));
    dispatcher.set_client(WeakClientInner::downgrade(&client.inner));
    assert!(client.inner.llm_inference.set(dispatcher).is_ok());
    client.inner.router.ensure_started(&client.inner);
    let response = tokio::time::timeout(
        Duration::from_secs(5),
        server.send_request("llmInference.unknown", Some(serde_json::json!({}))),
    )
    .await;
    client.force_stop();
    server.force_close();
    assert!(
        response
            .unwrap()
            .unwrap()
            .error
            .unwrap()
            .message
            .contains("unknown llmInference")
    );
}

mod cafe_metrics;

#[tokio::test]
async fn custom_streams_forward_optional_oauth_configuration() {
    for (entra, github) in [
        (None, None),
        (
            Some(EntraAuthConfig {
                client_id: "host-entra-client".into(),
                mats_app_name: None,
                one_auth_application_id: None,
            }),
            Some(("fixture-app", Some("fixture-oauth-secret"))),
        ),
        (
            Some(EntraAuthConfig {
                client_id: "host-entra-client".into(),
                mats_app_name: Some("Host App".into()),
                one_auth_application_id: Some("host-native-descriptor".into()),
            }),
            Some(("fixture-app", None)),
        ),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let (client_stream, server_stream) = tokio::io::duplex(8192);
        let (client_read, client_write) = tokio::io::split(client_stream);
        let (server_read, server_write) = tokio::io::split(server_stream);
        let entra_options = entra.clone().map(Into::into);
        let client = match github {
            Some((id, secret)) => Client::from_streams_with_auth_options(
                ClientMode::CodingAgent,
                client_read,
                client_write,
                temp.path().to_owned(),
                entra_options,
                &ClientGitHubOptions {
                    client_id: Some(id.into()),
                    client_secret: secret.map(Into::into),
                    ..Default::default()
                },
            ),
            None => Client::from_streams_with_entra_options(
                ClientMode::CodingAgent,
                client_read,
                client_write,
                temp.path().to_owned(),
                entra_options,
            ),
        }
        .unwrap();
        let (notifications, _) = mpsc::unbounded_channel();
        let (requests, _) = tokio::sync::mpsc::unbounded_channel();
        let server =
            jsonrpc::JsonRpcClient::new(server_write, server_read, notifications, requests);
        let (captured, mut received) = tokio::sync::mpsc::unbounded_channel();
        server
            .register_request_handler(
                "connect",
                Arc::new(move |params| {
                    captured.send(params).unwrap();
                    Box::pin(async {
                        Ok(serde_json::json!({
                            "ok": true, "protocolVersion": 4, "version": "test",
                        }))
                    })
                }),
            )
            .unwrap();
        let result =
            tokio::time::timeout(Duration::from_secs(5), client.verify_protocol_version()).await;
        client.force_stop();
        server.force_close();
        result.unwrap().unwrap();
        let params = received.try_recv().unwrap();
        assert_eq!(
            params.get("githubClientId"),
            github.map(|(id, _)| id.into()).as_ref()
        );
        assert_eq!(
            params.get("githubClientSecret"),
            github
                .and_then(|(_, secret)| secret.map(Into::into))
                .as_ref()
        );
        assert_eq!(
            params.get("entra"),
            entra
                .map(|config| {
                    let mut expected = serde_json::json!({ "clientId": config.client_id });
                    if let Some(name) = config.mats_app_name {
                        expected["matsAppName"] = name.into();
                    }
                    if let Some(id) = config.one_auth_application_id {
                        expected["oneAuthApplicationId"] = id.into();
                    }
                    expected
                })
                .as_ref(),
        );
    }
}

#[tokio::test]
async fn settings_apply_top_key_preserves_value_presence_on_wire() {
    use crate::generated::api_types::UserSettingsApplyTopKeyRequest;

    for (name, value, delete) in [
        ("omitted", None, Some(false)),
        ("explicit null", Some(serde_json::Value::Null), None),
        ("value", Some(serde_json::json!("chosen")), None),
        ("delete", None, Some(true)),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let (client_stream, server_stream) = tokio::io::duplex(8192);
        let (client_read, client_write) = tokio::io::split(client_stream);
        let (server_read, server_write) = tokio::io::split(server_stream);
        let client = Client::from_streams(
            crate::ClientMode::CodingAgent,
            client_read,
            client_write,
            temp.path().to_owned(),
        )
        .unwrap();
        let (notifications, _) = mpsc::unbounded_channel();
        let (requests, _) = tokio::sync::mpsc::unbounded_channel();
        let server =
            jsonrpc::JsonRpcClient::new(server_write, server_read, notifications, requests);
        let (captured, mut received) = tokio::sync::mpsc::unbounded_channel();
        server
            .register_request_handler(
                "user.settings.applyTopKey",
                Arc::new(move |params| {
                    captured.send(params).unwrap();
                    Box::pin(async { Ok(serde_json::json!({ "status": "ok" })) })
                }),
            )
            .unwrap();

        let result = tokio::time::timeout(
            Duration::from_secs(5),
            client
                .rpc()
                .user()
                .settings()
                .apply_top_key(UserSettingsApplyTopKeyRequest {
                    canonical_path: vec!["model".to_owned()],
                    top_key: "model".to_owned(),
                    value: value.clone(),
                    delete,
                    complete_staff_update_channel_migration: None,
                }),
        )
        .await;
        client.force_stop();
        server.force_close();

        result.expect(name).expect(name);
        let params = received.try_recv().expect(name);
        assert_eq!(params.get("value"), value.as_ref(), "{name}: {params}");
    }
}

#[test]
fn default_transport_values_resolve_without_process_state() {
    assert!(matches!(
        RuntimeConnection::default_for_value(None, Default::default()).unwrap(),
        RuntimeConnection::InProcess(_)
    ));
    assert!(matches!(
        RuntimeConnection::default_for_value(Some(""), Default::default()).unwrap(),
        RuntimeConnection::InProcess(_)
    ));
    assert!(matches!(
        RuntimeConnection::default_for_value(Some("stdio"), Default::default()).unwrap(),
        RuntimeConnection::SpawnedStdio(_)
    ));
    assert!(matches!(
        RuntimeConnection::default_for_value(Some("INPROCESS"), Default::default()).unwrap(),
        RuntimeConnection::InProcess(_)
    ));
    let error = RuntimeConnection::default_for_value(Some("tcp"), Default::default()).unwrap_err();
    assert!(matches!(error.kind(), ErrorKind::InvalidConfig));
    let message = error.message().expect("error message");
    assert!(
        message.contains(DEFAULT_CONNECTION_ENV_VAR) && message.contains("'tcp'"),
        "{message}"
    );
}

#[cfg(feature = "runtime")]
#[test]
fn default_runtime_factory_uses_platform_keys_and_last_entry() {
    const CHILD_CASE: &str = "COPILOT_SDK_DEFAULT_TRANSPORT_ENV_TEST";
    if let Ok(case) = std::env::var(CHILD_CASE) {
        let runtime = RuntimeConnection::for_default(OwnedRuntimeOptions::new()).unwrap();
        if cfg!(windows) && case == "casing" {
            assert!(
                matches!(runtime, RuntimeConnection::InProcess(_)),
                "{runtime:?}"
            );
        } else {
            assert!(
                matches!(runtime, RuntimeConnection::SpawnedStdio(_)),
                "{runtime:?}"
            );
        }
        return;
    }

    let directory = tempfile::tempdir().unwrap();
    for case in ["casing", "duplicates"] {
        let mut command =
            std::process::Command::new(std::env::current_exe().expect("locate test executable"));
        command
            .args([
                "--exact",
                "tests::default_runtime_factory_uses_platform_keys_and_last_entry",
                "--nocapture",
            ])
            .current_dir(directory.path())
            .env(CHILD_CASE, case)
            .env(DEFAULT_CONNECTION_ENV_VAR, "stdio");
        match case {
            "casing" => {
                command.env("copilot_sdk_default_connection", "inprocess");
            }
            "duplicates" => {
                command
                    .env(DEFAULT_CONNECTION_ENV_VAR, "inprocess")
                    .env(DEFAULT_CONNECTION_ENV_VAR, "stdio");
            }
            _ => unreachable!(),
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command.output().expect("run isolated transport selection");
        assert!(
            output.status.success(),
            "{case}: {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}

#[cfg(feature = "runtime")]
#[test]
fn default_runtime_factory_captures_environment() {
    const CHILD: &str = "COPILOT_SDK_DEFAULT_FACTORY_TEST";
    if std::env::var_os(CHILD).is_some() {
        let runtime = RuntimeConnection::for_default(
            OwnedRuntimeOptions::new()
                .with_base_directory("owned-home")
                .with_session_idle_timeout_seconds(0),
        )
        .unwrap();
        // This subprocess runs only this synchronous test, with no runtime workers.
        unsafe { std::env::set_var(DEFAULT_CONNECTION_ENV_VAR, "invalid-after-factory") };
        let startup = ClientOptions::new(crate::ClientMode::CodingAgent)
            .with_runtime(runtime)
            .into_startup()
            .unwrap();
        assert!(matches!(startup.transport, Transport::InProcess));
        assert_eq!(
            startup.base_directory.as_deref(),
            Some(Path::new("owned-home"))
        );
        assert_eq!(startup.session_idle_timeout_seconds, Some(0));
        assert!(RuntimeConnection::for_default(Default::default()).is_err());
        return;
    }
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "tests::default_runtime_factory_captures_environment",
        ])
        .current_dir(std::env::current_dir().unwrap())
        .env(CHILD, "1")
        .env(DEFAULT_CONNECTION_ENV_VAR, "InPrOcEsS");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "factory subprocess failed: {}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn inprocess_captures_the_client_telemetry_option_without_changing_other_settings() {
    for disabled in [false, true] {
        let options = ClientOptions::new(crate::ClientMode::CodingAgent)
            .with_runtime(
                RuntimeConnection::for_default(
                    OwnedRuntimeOptions::new().with_base_directory("isolated-state"),
                )
                .expect("valid runtime default"),
            )
            .with_github(|group| group.with_token("fixture-token"))
            .with_observability(|group| group.with_disable_client_telemetry(disabled))
            .into_startup()
            .unwrap();
        let environment = inprocess_environment(&options).unwrap();
        assert!(environment.contains(&("COPILOT_HOME".to_owned(), "isolated-state".to_owned())));
        assert!(environment.contains(&(
            "COPILOT_SDK_AUTH_TOKEN".to_owned(),
            "fixture-token".to_owned()
        )));
        assert_eq!(
            environment
                .iter()
                .any(|(key, value)| key == "COPILOT_TELEMETRY_DISABLED" && value == "true"),
            disabled
        );
    }
}

#[test]
fn inprocess_sends_only_typed_overrides() {
    let options = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(
            RuntimeConnection::for_default(
                OwnedRuntimeOptions::new().with_base_directory("isolated-state"),
            )
            .expect("valid runtime default"),
        )
        .into_startup()
        .unwrap();
    let environment = inprocess_environment(&options).unwrap();
    assert_eq!(
        environment,
        vec![
            ("COPILOT_HOME".to_owned(), "isolated-state".to_owned()),
            (
                "COPILOT_CACHE_HOME".to_owned(),
                Path::new("isolated-state")
                    .join("cache")
                    .to_string_lossy()
                    .into_owned(),
            ),
        ]
    );
    assert!(
        inprocess_environment(
            &ClientOptions::new(crate::ClientMode::CodingAgent)
                .into_startup()
                .unwrap()
        )
        .unwrap()
        .is_empty()
    );
}

#[test]
fn native_cli_cache_directory_replaces_the_base_directory_cache() {
    let mut options = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(RuntimeConnection::for_in_process(
            InProcessRuntimeOptions::new()
                .with_owned(|owned| owned.with_base_directory("isolated-state")),
        ))
        .into_startup()
        .unwrap();
    options.in_process_cache_directory = Some("platform-cache".to_owned());
    assert_eq!(
        inprocess_environment(&options).unwrap(),
        vec![
            ("COPILOT_HOME".to_owned(), "isolated-state".to_owned()),
            ("COPILOT_CACHE_HOME".to_owned(), "platform-cache".to_owned()),
        ]
    );
}

#[test]
fn an_ignored_inherited_sdk_token_yields_only_to_another_token_source() {
    let mut options = ClientOptions::new(crate::ClientMode::CodingAgent)
        .into_startup()
        .unwrap();
    options.in_process_ignore_inherited_sdk_token = true;
    let blank = vec![("COPILOT_SDK_AUTH_TOKEN".to_owned(), String::new())];
    assert_eq!(inprocess_environment(&options).unwrap(), blank);
    // A named variable, which can be COPILOT_SDK_AUTH_TOKEN itself, holds the token.
    options.in_process_auth_token_env_var = Some("COPILOT_SDK_AUTH_TOKEN".to_owned());
    assert!(inprocess_environment(&options).unwrap().is_empty());
    options.in_process_auth_token_env_var = None;
    options.github_token = Some("explicit".to_owned());
    assert_eq!(
        inprocess_environment(&options).unwrap(),
        vec![("COPILOT_SDK_AUTH_TOKEN".to_owned(), "explicit".to_owned())]
    );
}

#[test]
fn build_command_honors_the_client_telemetry_option_over_an_environment_override() {
    let options = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(RuntimeConnection::for_spawned_stdio(
            SpawnedProcessOptions::new().with_env([("COPILOT_TELEMETRY_DISABLED", "false")]),
        ))
        .with_observability(|group| group.with_disable_client_telemetry(true))
        .into_startup()
        .unwrap();
    let command = build_command(Path::new("copilot"), &options, Path::new("."));
    assert_eq!(
        env_value(&command, "COPILOT_TELEMETRY_DISABLED"),
        Some(std::ffi::OsStr::new("true"))
    );
}

/// The original `io::Error` of a failed spawn, found by walking the source chain.
fn spawn_os_error(error: &Error) -> Option<&std::io::Error> {
    let mut source = std::error::Error::source(error);
    while let Some(current) = source {
        if let Some(os_error) = current.downcast_ref::<std::io::Error>() {
            return Some(os_error);
        }
        source = std::error::Error::source(current);
    }
    None
}

async fn spawn_error(program: PathBuf, working_directory: &Path, tcp: bool) -> Error {
    let process = SpawnedProcessOptions::new()
        .with_program(CliProgram::Path(program))
        .with_working_directory(working_directory);
    let runtime = if tcp {
        RuntimeConnection::SpawnedTcp(SpawnedTcpRuntimeOptions {
            process,
            port: 0,
            connection_token: None,
        })
    } else {
        RuntimeConnection::SpawnedStdio(process)
    };
    let options = ClientOptions::new(crate::ClientMode::CodingAgent).with_runtime(runtime);
    match Client::start(options).await {
        Ok(_) => panic!("start unexpectedly spawned the CLI"),
        Err(error) => error,
    }
}

#[tokio::test]
async fn spawn_failure_names_a_working_directory_that_is_missing_or_not_a_directory() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("file");
    std::fs::write(&file, "").unwrap();
    let program = std::env::current_exe().unwrap();
    for tcp in [false, true] {
        for working_directory in [temp.path().join("missing"), file.clone()] {
            let error = spawn_error(program.clone(), &working_directory, tcp).await;
            assert_eq!(error.kind(), &ErrorKind::Io);
            let expected = format!(
                "working directory {} does not exist or is not a directory: ",
                working_directory.display()
            );
            assert!(error.to_string().starts_with(&expected), "{error}");
            let os_error = spawn_os_error(&error).expect("the io::Error stays in the source chain");
            assert!(os_error.raw_os_error().is_some(), "{os_error:?}");
        }
    }
}

#[cfg(unix)]
#[tokio::test]
async fn spawn_failure_does_not_blame_a_working_directory_it_cannot_inspect() {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempfile::tempdir().unwrap();
    let parent = temp.path().join("locked");
    let working_directory = parent.join("cwd");
    std::fs::create_dir_all(&working_directory).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o000)).unwrap();
    // Root, or a filesystem that ignores modes, can still inspect the directory.
    let inspectable = std::fs::metadata(&working_directory).is_ok();
    let program = temp.path().join("missing-copilot");
    let error = spawn_error(program.clone(), &working_directory, false).await;
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    if inspectable {
        return;
    }
    assert_eq!(error.kind(), &ErrorKind::Io);
    let expected = format!(
        "failed to start {} in {}: ",
        program.display(),
        working_directory.display()
    );
    assert!(error.to_string().starts_with(&expected), "{error}");
}

#[tokio::test]
async fn spawn_failure_names_a_missing_program_and_its_working_directory() {
    let temp = tempfile::tempdir().unwrap();
    let program = temp.path().join("missing-copilot");
    for tcp in [false, true] {
        let error = spawn_error(program.clone(), temp.path(), tcp).await;
        assert_eq!(error.kind(), &ErrorKind::Io);
        let expected = format!(
            "failed to start {} in {}: ",
            program.display(),
            temp.path().display()
        );
        assert!(error.to_string().starts_with(&expected), "{error}");
        let os_error = spawn_os_error(&error).expect("the io::Error stays in the source chain");
        assert!(os_error.raw_os_error().is_some(), "{os_error:?}");
    }
}

#[cfg(not(feature = "in-process"))]
#[tokio::test]
async fn inprocess_requires_cargo_feature() {
    let error = Client::start(
        ClientOptions::new(crate::ClientMode::CodingAgent).with_runtime(
            RuntimeConnection::for_in_process(InProcessRuntimeOptions::new()),
        ),
    )
    .await
    .unwrap_err();

    assert!(error.to_string().contains("in-process"));
}

#[test]
fn build_command_supplies_typed_github_token_regardless_of_environment() {
    let key = "COPILOT_SDK_AUTH_TOKEN";
    for (transport, token) in [
        (
            Transport::SpawnedStdio(SpawnedProcessOptions::new().with_env_remove([key])),
            "secret",
        ),
        (
            Transport::SpawnedStdio(SpawnedProcessOptions::new().with_env([(key, "from-env")])),
            "from-options",
        ),
        (Default::default(), "just-the-token"),
    ] {
        let opts = StartupOptions {
            github_token: Some(token.to_owned()),
            transport,
            ..StartupOptions::default()
        };
        let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
        let value = cmd
            .as_std()
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new(key))
            .and_then(|(_, v)| v);
        assert_eq!(value, Some(std::ffi::OsStr::new(token)));
    }
}

#[test]
fn internal_test_options_override_owned_runtime_configuration() {
    let options = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(RuntimeConnection::for_spawned_stdio(
            SpawnedProcessOptions::new()
                .with_env([("HTTP_PROXY", "inherited"), ("UNRELATED", "preserved")]),
        ))
        .with_internal_test_options(InternalTestOptions {
            copilot_api_url: Some("http://replay".into()),
            github_api_url: Some("http://github-replay".into()),
            proxy_url: Some("http://interception".into()),
            no_proxy: Some(String::new()),
            ca_certificate_path: Some("/test/ca.pem".into()),
        })
        .into_startup()
        .unwrap();
    let command = build_command(Path::new("/bin/echo"), &options, Path::new("/tmp"));
    let environment = inprocess_environment(&options).unwrap();
    for (key, expected) in [
        ("COPILOT_API_URL", "http://replay"),
        ("COPILOT_DEBUG_GITHUB_API_URL", "http://github-replay"),
        ("HTTP_PROXY", "http://interception"),
        ("HTTPS_PROXY", "http://interception"),
        ("NO_PROXY", ""),
        ("NODE_EXTRA_CA_CERTS", "/test/ca.pem"),
        ("SSL_CERT_FILE", "/test/ca.pem"),
        ("REQUESTS_CA_BUNDLE", "/test/ca.pem"),
        ("CURL_CA_BUNDLE", "/test/ca.pem"),
        ("GIT_SSL_CAINFO", "/test/ca.pem"),
    ] {
        assert_eq!(
            env_value(&command, key),
            Some(std::ffi::OsStr::new(expected)),
            "{key}"
        );
        assert_eq!(
            environment
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.as_str()),
            Some(expected),
            "{key}"
        );
    }
    assert_eq!(
        env_value(&command, "UNRELATED"),
        Some(std::ffi::OsStr::new("preserved"))
    );
    assert_eq!(
        options
            .transport
            .spawned_process()
            .unwrap()
            .env
            .as_ref()
            .unwrap()[0]
            .1,
        std::ffi::OsStr::new("inherited")
    );
}

fn build_command(program: &Path, options: &StartupOptions, cwd: &Path) -> Command {
    let default_process = SpawnedProcessOptions::default();
    Client::build_command(
        program,
        options,
        options
            .transport
            .spawned_process()
            .unwrap_or(&default_process),
        cwd,
    )
}

fn env_value<'a>(cmd: &'a tokio::process::Command, key: &str) -> Option<&'a std::ffi::OsStr> {
    cmd.as_std()
        .get_envs()
        .find(|(k, _)| {
            if cfg!(windows) {
                k.as_encoded_bytes().eq_ignore_ascii_case(key.as_bytes())
            } else {
                *k == std::ffi::OsStr::new(key)
            }
        })
        .and_then(|(_, v)| v)
}

#[test]
fn build_command_sets_otel_env_when_telemetry_enabled() {
    let opts = StartupOptions {
        telemetry: Some(TelemetryConfig {
            otlp_endpoint: Some("http://collector:4318".to_string()),
            otlp_protocol: Some(OtlpHttpProtocol::HttpProtobuf),
            file_path: Some(PathBuf::from("/var/log/copilot.jsonl")),
            exporter_type: Some(OtelExporterType::OtlpHttp),
            source_name: Some("my-app".to_string()),
            capture_content: Some(true),
        }),
        ..StartupOptions::default()
    };
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    validate_runtime_startup_options(&opts).unwrap();
    let environment = inprocess_environment(&opts).unwrap();
    for (key, value) in [
        ("COPILOT_OTEL_ENABLED", "true"),
        ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://collector:4318"),
        ("OTEL_EXPORTER_OTLP_PROTOCOL", "http/protobuf"),
        ("COPILOT_OTEL_FILE_EXPORTER_PATH", "/var/log/copilot.jsonl"),
        ("COPILOT_OTEL_EXPORTER_TYPE", "otlp-http"),
        ("COPILOT_OTEL_SOURCE_NAME", "my-app"),
        ("OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT", "SPAN_ONLY"),
        ("OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT", "true"),
    ] {
        assert_eq!(
            env_value(&cmd, key),
            Some(std::ffi::OsStr::new(value)),
            "{key}"
        );
        assert!(
            environment
                .iter()
                .any(|(name, setting)| name == key && setting == value),
            "missing in-process telemetry setting {key:?}={value:?}"
        );
    }
}

#[test]
fn attached_runtime_rejects_runtime_startup_configuration() {
    type ConfigureOptions = fn(StartupOptions) -> StartupOptions;
    let cases: [(&str, ConfigureOptions); 8] = [
        ("github.token", |mut options| {
            options.github_token = Some(String::new());
            options
        }),
        ("github.use_logged_in_user", |mut options| {
            options.use_logged_in_user = Some(false);
            options
        }),
        ("observability.log_level", |mut options| {
            options.log_level = Some(LogLevel::Info);
            options
        }),
        (
            "runtime.owned.session_idle_timeout_seconds",
            |mut options| {
                options.session_idle_timeout_seconds = Some(0);
                options
            },
        ),
        ("observability.telemetry", |mut options| {
            options.telemetry = Some(TelemetryConfig::default());
            options
        }),
        ("runtime.owned.base_directory", |mut options| {
            options.base_directory = Some(PathBuf::new());
            options
        }),
        ("observability.disable_client_telemetry", |mut options| {
            options.disable_client_telemetry = true;
            options
        }),
        ("internal_test_options", |mut options| {
            options.internal_test_options = Some(InternalTestOptions::default());
            options
        }),
    ];
    for attached_tcp in [false, true] {
        for (name, configure) in cases {
            let mut options = StartupOptions::default();
            if attached_tcp {
                options.transport = Transport::Tcp {
                    host: "127.0.0.1".into(),
                    port: 1,
                    connection_token: None,
                };
            } else {
                options.transport = Transport::InProcess;
                options.in_process_server_id = Some(42);
            }
            validate_runtime_startup_options(&options)
                .expect("an attached runtime accepts omitted startup settings");
            let error = validate_runtime_startup_options(&configure(options)).expect_err(&format!(
                "{name} must not silently configure an attached runtime"
            ));
            assert_eq!(error.kind(), &ErrorKind::InvalidConfig, "{name}: {error}");
            assert!(error.to_string().contains(name), "{name}: {error}");
            assert!(
                error.to_string().contains("requires an owned runtime"),
                "{name}: {error}"
            );
        }
    }
}

#[test]
fn owned_inprocess_runtime_enables_otel_without_exporter_settings() {
    let opts = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(RuntimeConnection::for_in_process(
            InProcessRuntimeOptions::new(),
        ))
        .with_observability(|group| group.with_telemetry(TelemetryConfig::default()))
        .into_startup()
        .unwrap();
    validate_runtime_startup_options(&opts).unwrap();
    assert_eq!(
        inprocess_environment(&opts).unwrap(),
        vec![("COPILOT_OTEL_ENABLED".to_owned(), "true".to_owned())]
    );
}

#[test]
fn build_command_sets_standard_and_legacy_capture_modes() {
    for (capture, mode) in [(true, "SPAN_ONLY"), (false, "NO_CONTENT")] {
        let opts = StartupOptions {
            telemetry: Some(TelemetryConfig::new().with_capture_content(capture)),
            ..StartupOptions::default()
        };
        let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
        assert_eq!(
            env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
            Some(std::ffi::OsStr::new(mode)),
        );
        assert_eq!(
            env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"),
            Some(std::ffi::OsStr::new(if capture { "true" } else { "false" })),
        );
        let environment = inprocess_environment(&opts).unwrap();
        assert!(environment.contains(&(
            "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT".to_owned(),
            mode.to_owned()
        )));
        assert!(environment.contains(&(
            "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT".to_owned(),
            capture.to_string()
        )));
    }
}

#[test]
fn build_command_sets_only_configured_otel_env() {
    let endpoint_only = TelemetryConfig {
        otlp_endpoint: Some("http://collector:4318".to_string()),
        ..Default::default()
    };
    // Setting one field also enables OTel; no other field leaks as an env var.
    for (telemetry, expected) in [
        (None, &[][..]),
        (
            Some(endpoint_only),
            &[
                ("COPILOT_OTEL_ENABLED", "true"),
                ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://collector:4318"),
            ][..],
        ),
    ] {
        let opts = StartupOptions {
            telemetry,
            ..StartupOptions::default()
        };
        let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
        for key in [
            "COPILOT_OTEL_ENABLED",
            "OTEL_EXPORTER_OTLP_ENDPOINT",
            "OTEL_EXPORTER_OTLP_PROTOCOL",
            "COPILOT_OTEL_FILE_EXPORTER_PATH",
            "COPILOT_OTEL_EXPORTER_TYPE",
            "COPILOT_OTEL_SOURCE_NAME",
            "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT",
            "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT",
        ] {
            let value = expected
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| std::ffi::OsStr::new(*value));
            assert_eq!(env_value(&cmd, key), value, "{key}");
        }
    }
}

#[test]
fn build_command_typed_telemetry_overrides_environment() {
    let opts = StartupOptions {
        telemetry: Some(TelemetryConfig {
            otlp_endpoint: Some("http://from-config:4318".to_string()),
            capture_content: Some(true),
            ..Default::default()
        }),
        transport: Transport::SpawnedStdio(SpawnedProcessOptions {
            env: Some(vec![
                (
                    std::ffi::OsString::from("OTEL_EXPORTER_OTLP_ENDPOINT"),
                    std::ffi::OsString::from("http://from-user-env:4318"),
                ),
                (
                    std::ffi::OsString::from("OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
                    std::ffi::OsString::from("NO_CONTENT"),
                ),
                (
                    std::ffi::OsString::from("OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"),
                    std::ffi::OsString::from("false"),
                ),
            ]),
            ..Default::default()
        }),
        ..StartupOptions::default()
    };
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    assert_eq!(
        env_value(&cmd, "OTEL_EXPORTER_OTLP_ENDPOINT"),
        Some(std::ffi::OsStr::new("http://from-config:4318")),
        "explicit telemetry config should override process.env",
    );
    assert_eq!(
        env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
        Some(std::ffi::OsStr::new("SPAN_ONLY")),
    );
    assert_eq!(
        env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"),
        Some(std::ffi::OsStr::new("true")),
    );
}

#[test]
fn build_command_preserves_capture_environment_when_typed_setting_is_omitted() {
    for legacy in ["false", "TrUe", "invalid"] {
        let opts = StartupOptions {
            telemetry: Some(TelemetryConfig::new()),
            transport: Transport::SpawnedStdio(SpawnedProcessOptions {
                env: Some(vec![(
                    "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT".into(),
                    legacy.into(),
                )]),
                ..Default::default()
            }),
            ..StartupOptions::default()
        };
        let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
        assert_eq!(
            env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
            None,
        );
        assert_eq!(
            env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"),
            Some(std::ffi::OsStr::new(legacy)),
        );
    }
}

#[test]
fn build_command_typed_capture_overrides_legacy_environment_removal() {
    let opts = StartupOptions {
        telemetry: Some(TelemetryConfig::new().with_capture_content(true)),
        transport: Transport::SpawnedStdio(
            SpawnedProcessOptions::new()
                .with_env_remove(["OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"]),
        ),
        ..StartupOptions::default()
    };
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    assert_eq!(
        env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
        Some(std::ffi::OsStr::new("SPAN_ONLY")),
    );
    assert_eq!(
        env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"),
        Some(std::ffi::OsStr::new("true")),
    );
}

#[test]
fn build_command_capture_env_keys_follow_platform_casing() {
    for configured in [false, true] {
        for duplicate in [false, true] {
            let mut env: Vec<(OsString, OsString)> = Vec::new();
            if duplicate {
                env.push((
                    "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT".into(),
                    if configured { "true" } else { "false" }.into(),
                ));
            }
            env.push((
                "otel_instrumentation_genai_capture_message_content".into(),
                if configured { "false" } else { "true" }.into(),
            ));
            let opts = StartupOptions {
                telemetry: Some(TelemetryConfig::new().with_capture_content(configured)),
                transport: Transport::SpawnedStdio(SpawnedProcessOptions::new().with_env(env)),
                ..StartupOptions::default()
            };
            let cmd = build_command(Path::new("copilot"), &opts, Path::new("."));
            let capture = configured;
            assert_eq!(
                env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
                Some(std::ffi::OsStr::new(if capture {
                    "SPAN_ONLY"
                } else {
                    "NO_CONTENT"
                })),
                "configured={configured}, duplicate={duplicate}",
            );
        }
    }
}

#[test]
fn build_command_capture_env_removals_follow_platform_casing() {
    let opts = StartupOptions {
        telemetry: Some(TelemetryConfig::new().with_capture_content(false)),
        transport: Transport::SpawnedStdio(SpawnedProcessOptions {
            env: Some(vec![(
                "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT".into(),
                "true".into(),
            )]),
            env_remove: vec!["otel_instrumentation_genai_capture_message_content".into()],
            ..Default::default()
        }),
        ..StartupOptions::default()
    };
    let cmd = build_command(Path::new("copilot"), &opts, Path::new("."));
    let capture = false;
    assert_eq!(
        env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"),
        Some(std::ffi::OsStr::new(if capture {
            "SPAN_ONLY"
        } else {
            "NO_CONTENT"
        })),
    );
    assert_eq!(
        env_value(&cmd, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"),
        Some(std::ffi::OsStr::new("false")),
    );
}

#[test]
fn build_command_sets_copilot_home_env_when_configured() {
    let opts = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(
            RuntimeConnection::for_default(
                OwnedRuntimeOptions::new().with_base_directory(PathBuf::from("/custom/copilot")),
            )
            .expect("valid runtime default"),
        )
        .into_startup()
        .unwrap();
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    assert_eq!(
        env_value(&cmd, "COPILOT_HOME"),
        Some(std::ffi::OsStr::new("/custom/copilot")),
    );

    let opts = ClientOptions::new(crate::ClientMode::CodingAgent)
        .into_startup()
        .unwrap();
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    assert!(env_value(&cmd, "COPILOT_HOME").is_none());
}

#[test]
fn build_command_sets_connection_token_env_when_configured() {
    let opts = ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(RuntimeConnection::for_spawned_tcp(
            SpawnedTcpRuntimeOptions {
                process: SpawnedProcessOptions::new(),
                port: 0,
                connection_token: Some("secret-token".to_string()),
            },
        ))
        .into_startup()
        .unwrap();
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    assert_eq!(
        env_value(&cmd, "COPILOT_CONNECTION_TOKEN"),
        Some(std::ffi::OsStr::new("secret-token")),
    );

    let opts = ClientOptions::new(crate::ClientMode::CodingAgent)
        .into_startup()
        .unwrap();
    let cmd = build_command(Path::new("/bin/echo"), &opts, Path::new("/tmp"));
    assert!(env_value(&cmd, "COPILOT_CONNECTION_TOKEN").is_none());
}

#[tokio::test]
async fn empty_mode_requires_persistence_for_spawned_transports() {
    let temp = tempfile::tempdir().unwrap();
    let process = SpawnedProcessOptions::new().with_program(temp.path().join("missing-runtime"));
    for runtime in [
        RuntimeConnection::SpawnedStdio(process.clone()),
        RuntimeConnection::SpawnedTcp(SpawnedTcpRuntimeOptions {
            process,
            port: 0,
            connection_token: None,
        }),
    ] {
        let options = ClientOptions::new(ClientMode::Empty).with_runtime(runtime);
        let error = Client::start(options).await.unwrap_err();
        assert_eq!(error.kind(), &ErrorKind::InvalidConfig, "{error}");
        assert!(
            error
                .to_string()
                .contains("no implicit ~/.copilot fallback"),
            "{error}"
        );
    }
}

#[tokio::test]
async fn start_rejects_empty_connection_token() {
    for runtime in [
        RuntimeConnection::for_spawned_tcp(SpawnedTcpRuntimeOptions {
            process: SpawnedProcessOptions::new()
                .with_program(CliProgram::Path(PathBuf::from("/bin/echo"))),
            port: 0,
            connection_token: Some(String::new()),
        }),
        RuntimeConnection::Tcp(TcpRuntimeOptions {
            host: "127.0.0.1".to_string(),
            port: 1,
            connection_token: Some(String::new()),
        }),
    ] {
        let opts = ClientOptions::new(crate::ClientMode::CodingAgent).with_runtime(runtime);
        let err = Client::start(opts).await.unwrap_err();
        assert!(
            matches!(err.kind(), ErrorKind::InvalidConfig),
            "got {err:?}"
        );
    }
}

#[tokio::test]
async fn start_rejects_invalid_tcp_endpoint_before_connecting() {
    for (host, port) in [("http://127.0.0.1", 8080), ("127.0.0.1", 0)] {
        let options = ClientOptions::new(crate::ClientMode::CodingAgent)
            .with_runtime(RuntimeConnection::for_tcp(host, port));
        let error = Client::start(options).await.unwrap_err();
        assert!(
            matches!(error.kind(), ErrorKind::InvalidConfig),
            "{host}:{port}: {error:?}"
        );
        assert!(
            error.to_string().contains("TCP connection requires"),
            "{host}:{port}: {error:?}"
        );
    }
}

#[test]
fn session_idle_timeout_args_emit_only_positive_values() {
    for (seconds, expected) in [(0, vec![]), (300, vec!["--session-idle-timeout", "300"])] {
        let opts = StartupOptions {
            session_idle_timeout_seconds: Some(seconds),
            ..StartupOptions::default()
        };
        assert_eq!(Client::session_idle_timeout_args(&opts), expected);
    }
}

#[test]
fn in_process_auth_args_carry_the_native_entra_descriptor() {
    let entra = types::EntraAuthOptions {
        mats_app_name: Some("copilot-cli".to_owned()),
        one_auth_application_id: Some("native-application".to_owned()),
        ..types::EntraAuthOptions::new("cli-client")
    };
    let sdk = StartupOptions {
        entra: Some(entra.clone()),
        ..StartupOptions::default()
    };
    assert!(Client::in_process_auth_args(&sdk).is_empty());
    let startup_entra = StartupOptions {
        entra: Some(entra.clone()),
        in_process_startup_entra: true,
        ..StartupOptions::default()
    };
    assert_eq!(
        Client::in_process_auth_args(&startup_entra),
        [
            "--entra-client-id=cli-client",
            "--entra-mats-app-name=copilot-cli",
            "--entra-one-auth-application-id=native-application",
        ]
    );
    let cli = StartupOptions {
        in_process_cli_host: true,
        in_process_auth_directory: Some("/home/user/.copilot".to_owned()),
        ..sdk
    };
    assert_eq!(
        Client::in_process_auth_args(&cli),
        [
            "--cli-sdk-server",
            "--entra-client-id=cli-client",
            "--entra-mats-app-name=copilot-cli",
            "--entra-one-auth-application-id=native-application",
            "--auth-config-dir=/home/user/.copilot",
        ]
    );
}

#[test]
fn in_process_cli_process_args_carry_the_allocator_and_broker_flags() {
    assert!(Client::in_process_cli_process_args(&StartupOptions::default()).is_empty());
    let cli = StartupOptions {
        in_process_cli_allocator_release: true,
        in_process_cli_debug_entra_broker_url: Some("http://127.0.0.1:9/broker".to_owned()),
        ..StartupOptions::default()
    };
    assert_eq!(
        Client::in_process_cli_process_args(&cli),
        [
            "--cli-allocator-release",
            "--cli-debug-entra-broker-url=http://127.0.0.1:9/broker",
        ]
    );
}

#[tokio::test]
async fn cli_startup_auth_rejects_another_credential_or_transport() {
    let token_env = || StartupOptions {
        transport: Transport::InProcess,
        in_process_auth_token_env_var: Some("SELECTED_TOKEN".to_owned()),
        ..Default::default()
    };
    let with_token = StartupOptions {
        github_token: Some("ghs_fixture".to_owned()),
        ..token_env()
    };
    let spawned_cli_host = StartupOptions {
        transport: Transport::SpawnedStdio(SpawnedProcessOptions::default()),
        in_process_cli_host: true,
        ..Default::default()
    };
    let spawned_auth_directory = StartupOptions {
        transport: Transport::SpawnedStdio(SpawnedProcessOptions::default()),
        in_process_auth_directory: Some("account".to_owned()),
        ..Default::default()
    };
    for (options, message) in [
        (with_token, "cannot be combined with another credential"),
        (spawned_cli_host, "requires SDK-owned in-process startup"),
        (
            spawned_auth_directory,
            "requires SDK-owned in-process startup",
        ),
    ] {
        let error = Client::start_with_options(options, None, None)
            .await
            .unwrap_err();
        assert!(
            matches!(error.kind(), ErrorKind::InvalidConfig),
            "{error:?}"
        );
        assert!(error.to_string().contains(message), "{error:?}");
    }
}

#[cfg(feature = "runtime")]
#[tokio::test]
#[allow(deprecated)]
async fn deprecated_auth_owner_fails_startup() {
    let mut runtime = InProcessRuntimeOptions::new();
    runtime.auth_owner = Some(Arc::new(|_: u32, _: u32| Ok(())));
    let error = Client::start(
        ClientOptions::new(crate::ClientMode::CodingAgent)
            .with_runtime(RuntimeConnection::for_in_process(runtime)),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(error.kind(), ErrorKind::InvalidConfig),
        "{error:?}"
    );
    assert!(
        error
            .to_string()
            .contains("InProcessRuntimeOptions::auth_owner is no longer supported"),
        "{error:?}"
    );
}

#[test]
fn log_level_args_emit_only_configured_levels() {
    for (level, expected) in [
        (None, vec![]),
        (Some(LogLevel::Debug), vec!["--log-level", "debug"]),
    ] {
        let mut opts = ClientOptions::new(crate::ClientMode::CodingAgent);
        if let Some(level) = level {
            opts = opts.with_observability(|group| group.with_log_level(level));
        }
        let opts = opts.into_startup().unwrap();
        assert_eq!(Client::log_level_args(&opts), expected);
    }
}

#[test]
fn cli_mode_opts_into_process_logging_without_changing_empty_mode_environment() {
    for (mode, expected) in [
        (ClientMode::Empty, None),
        (ClientMode::CodingAgent, Some("1")),
    ] {
        let options = ClientOptions::new(mode)
            .with_runtime(RuntimeConnection::SpawnedStdio(
                SpawnedProcessOptions::new()
                    .with_env([("COPILOT_RUNTIME_PROCESS_FILE_LOGGING", "opposite")]),
            ))
            .into_startup()
            .unwrap();
        let command = build_command(Path::new("copilot-runtime"), &options, Path::new("."));
        let actual = command
            .as_std()
            .get_envs()
            .find(|(key, _)| *key == std::ffi::OsStr::new("COPILOT_RUNTIME_PROCESS_FILE_LOGGING"))
            .and_then(|(_, value)| value);
        assert_eq!(
            actual,
            Some(std::ffi::OsStr::new(expected.unwrap_or("opposite"))),
            "mode: {mode:?}"
        );
    }
}

#[test]
fn client_options_debug_redacts_handler() {
    struct StubHandler;
    #[async_trait]
    impl ListModelsHandler for StubHandler {
        async fn list_models(&self) -> Result<Vec<Model>> {
            Ok(vec![])
        }
    }
    let opts = StartupOptions {
        on_list_models: Some(Arc::new(StubHandler)),
        github_token: Some("secret-token".into()),
        ..StartupOptions::default()
    };
    let debug = format!("{opts:?}");
    assert!(debug.contains("on_list_models: Some(\"<set>\")"));
    assert!(debug.contains("github_token: Some(\"<redacted>\")"));
    assert!(!debug.contains("secret-token"));
}

#[tokio::test(start_paused = true)]
async fn list_models_serializes_concurrent_cache_misses() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct SlowCountingHandler {
        calls: Arc<AtomicUsize>,
        models: Vec<Model>,
    }
    #[async_trait]
    impl ListModelsHandler for SlowCountingHandler {
        async fn list_models(&self) -> Result<Vec<Model>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            Ok(self.models.clone())
        }
    }

    let calls = Arc::new(AtomicUsize::new(0));
    let model = Model {
        id: "single-flight-model".into(),
        name: "Single Flight Model".into(),
        ..Default::default()
    };
    let handler: Arc<dyn ListModelsHandler> = Arc::new(SlowCountingHandler {
        calls: Arc::clone(&calls),
        models: vec![model],
    });
    let client = client_with_list_models_handler(handler);

    let (first, second) = tokio::join!(client.list_models(), client.list_models());
    assert_eq!(first.unwrap()[0].id, "single-flight-model");
    assert_eq!(second.unwrap()[0].id, "single-flight-model");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn connection_state_tracks_construction_stop_and_force_stop() {
    for force in [false, true] {
        let (client_write, _server_read) = tokio::io::duplex(8192);
        let (_server_write, client_read) = tokio::io::duplex(8192);
        let client = Client::from_streams(
            crate::ClientMode::CodingAgent,
            client_read,
            client_write,
            std::env::temp_dir(),
        )
        .unwrap();
        assert_eq!(*client.inner.state.lock(), ConnectionState::Connected);

        if force {
            client.force_stop();
        } else {
            client.stop().await.expect("stop a client with no child");
        }
        assert_eq!(
            *client.inner.state.lock(),
            ConnectionState::Disconnected,
            "force={force}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn cancelled_resume_session_unregisters_pending_session() {
    let (client_write, _server_read) = tokio::io::duplex(8192);
    let (_server_write, client_read) = tokio::io::duplex(8192);
    let client = Client::from_streams(
        crate::ClientMode::CodingAgent,
        client_read,
        client_write,
        std::env::temp_dir(),
    )
    .unwrap();
    assert!(client.startup_timings().is_none());
    let session_id = SessionId::new("resume-cancel-test");
    let handle = tokio::spawn({
        let client = client.clone();
        async move {
            client
                .resume_session(ResumeSessionOptions::new(session_id))
                .await
        }
    });

    wait_for_pending_session_registration(&client).await;
    handle.abort();
    let _ = handle.await;

    assert!(client.inner.router.session_ids().is_empty());
    client.force_stop();
}

#[cfg(any(unix, windows))]
#[tokio::test]
async fn dropping_last_client_kills_spawned_cli() {
    let temp = tempfile::tempdir().unwrap();
    let ready = temp.path().join("ready");
    // `Client::build_command` sets `kill_on_drop(true)`, so dropping the
    // `Child` the client owns would kill the process even if the client's
    // own drop never sent a kill. Turn it off so only that kill can stop it.
    let mut child = test_child_command(temp.path(), &ready)
        .kill_on_drop(false)
        .spawn()
        .unwrap();
    let exited = child.stdout.take().expect("piped child stdout");
    let (client_write, _server_read) = tokio::io::duplex(64);
    let (_server_write, client_read) = tokio::io::duplex(64);
    let client = Client::from_transport(
        client_read,
        jsonrpc::MessageWriter::stream(client_write),
        Some(process_tree::OwnedProcess::new(child, None)),
        temp.path().to_path_buf(),
        None,
        None,
        false,
        false,
        false,
        false,
        None,
        None,
        None,
        ClientMode::CodingAgent,
        None,
        None,
        false,
    )
    .unwrap();

    wait_for_test_child(&ready).await;
    drop(client);

    assert_test_child_killed(exited).await;
}

#[cfg(any(unix, windows))]
#[tokio::test]
async fn spawned_child_is_killed_when_dropped() {
    let temp = tempfile::tempdir().unwrap();
    let ready = temp.path().join("ready");
    let mut child = test_child_command(temp.path(), &ready).spawn().unwrap();
    let exited = child.stdout.take().expect("piped child stdout");

    wait_for_test_child(&ready).await;
    drop(child);

    assert_test_child_killed(exited).await;
}

/// A stdio runtime stand-in for the exit tests. It answers `connect`, `ping`
/// and `runtime.shutdown` and exits when its stdin ends. A `ping` whose
/// message is `exit:<mode>` makes it exit without answering, and
/// `reply:<mode>` makes it exit right after answering. Before exiting it starts
/// a process that keeps its stdio (`held`), one that does not (`released`), or
/// none (`none`). That process lives until the `KEEP` file is removed.
#[cfg(any(unix, windows))]
const EXITING_RUNTIME: &str = r#"
const fs = require("node:fs");
const { spawn } = require("node:child_process");
const holder = `const fs = require("node:fs");
setInterval(() => fs.existsSync(process.env.KEEP) || process.exit(0), 50);
setTimeout(() => process.exit(0), 60000);`;
function exit(mode) {
    if (mode !== "none") {
        spawn(process.execPath, ["-e", holder], {
            stdio: mode === "held" ? "inherit" : "ignore",
            // On Windows, Node ends the processes it started when it exits
            // unless they are detached.
            detached: process.platform === "win32",
            windowsHide: true,
        });
    }
    process.exit(0);
}
function reply(id, result, then) {
    const body = JSON.stringify({ jsonrpc: "2.0", id, result });
    process.stdout.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`, then);
}
let input = Buffer.alloc(0);
process.stdin.on("end", () => process.exit(0));
process.stdin.on("data", (chunk) => {
    input = Buffer.concat([input, chunk]);
    for (;;) {
        const end = input.indexOf("\r\n\r\n");
        if (end < 0) return;
        const length = Number(/Content-Length: *(\d+)/i.exec(input.subarray(0, end).toString())[1]);
        if (input.length < end + 4 + length) return;
        const request = JSON.parse(input.subarray(end + 4, end + 4 + length).toString());
        input = input.subarray(end + 4 + length);
        const message = String(request.params?.message ?? "");
        const [action, mode] = message.split(":");
        if (request.method === "connect") {
            reply(request.id, { ok: true, protocolVersion: 4, version: "test" });
        } else if (request.method === "ping" && action === "exit") {
            exit(mode);
        } else if (request.method === "ping" && action === "reply") {
            reply(request.id, { message: "replied", timestamp: "0" }, () => exit(mode));
        } else if (request.method === "ping") {
            reply(request.id, { message, timestamp: "0" });
        } else {
            reply(request.id, {});
        }
    }
});
"#;

/// Starts [`EXITING_RUNTIME`] as an owned stdio runtime through `Client::start`.
#[cfg(any(unix, windows))]
async fn start_exiting_runtime(temp: &Path) -> Client {
    let keep = temp.join("keep");
    std::fs::write(&keep, "").unwrap();
    Client::start(
        ClientOptions::new(crate::ClientMode::CodingAgent).with_runtime(
            RuntimeConnection::for_spawned_stdio(
                SpawnedProcessOptions::new()
                    .with_program(CliProgram::Path("node".into()))
                    .with_args(["-e", EXITING_RUNTIME, "--"])
                    .with_working_directory(temp)
                    .with_env(std::env::vars_os().chain([("KEEP".into(), keep.into_os_string())])),
            ),
        ),
    )
    .await
    .expect("start the stand-in runtime")
}

/// Requests on an owned stdio client end when the runtime exits, also while a
/// process it started holds its stdout open. Prints one line per row.
#[cfg(any(unix, windows))]
#[tokio::test]
async fn requests_end_when_the_owned_stdio_runtime_exits() {
    // (row, ping that makes the runtime exit, whether it answers that ping first)
    let rows = [
        ("no started process", "exit:none", false),
        ("started process released stdio", "exit:released", false),
        ("started process holds stdio", "exit:held", false),
        ("answered; process holds stdio", "reply:held", true),
    ];
    let mut failures = Vec::new();
    for (row, trigger, answered) in rows {
        let temp = tempfile::tempdir().unwrap();
        let client = start_exiting_runtime(temp.path()).await;
        assert_eq!(
            client.ping(Some("hello")).await.unwrap().message,
            "hello",
            "{row}"
        );

        let started = Instant::now();
        let in_flight = client.ping(Some(trigger)).await;
        let in_flight_ms = started.elapsed().as_millis();
        let in_flight_ok = match &in_flight {
            Ok(response) => answered && response.message == "replied",
            Err(error) => {
                !answered
                    && *error.kind() == ErrorKind::Protocol(ProtocolErrorKind::RequestCancelled)
                    && (!trigger.ends_with(":held")
                        || error.to_string().contains("the CLI process exited"))
            }
        };

        let started = Instant::now();
        let next = client.ping(Some("again")).await;
        let next_ms = started.elapsed().as_millis();
        let next_ok = matches!(&next, Err(error) if error.is_transport_failure());

        let started = Instant::now();
        let stopped = client.stop().await;
        let stop_ms = started.elapsed().as_millis();

        client.force_stop();
        println!(
            "ROW {row}: in-flight {in_flight:?} after {in_flight_ms} ms; \
             next {next:?} after {next_ms} ms; stop {stopped:?} after {stop_ms} ms"
        );
        if !(in_flight_ok && next_ok) {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "rows failed: {failures:?}");
}

#[cfg(all(unix, feature = "runtime"))]
#[tokio::test]
async fn externally_reaped_stdio_child_still_bounds_pending_requests() {
    let temp = tempfile::tempdir().unwrap();
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "exit 0"]).current_dir(temp.path());
    let (child, tree) = process_tree::spawn(&mut command).unwrap();
    let pid = child.id().unwrap();
    let mut process = process_tree::OwnedProcess::new(child, tree);
    while !process.has_exited().unwrap() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    // Reap only this exited child, before starting the watcher, so it must
    // observe ECHILD rather than winning a race to observe the zombie.
    let mut status = 0;
    assert_eq!(
        unsafe { libc::waitpid(pid as i32, &mut status, libc::WNOHANG) },
        pid as i32
    );

    let (client_write, _server_read) = tokio::io::duplex(8192);
    // Retaining the peer models a descendant keeping runtime stdout open.
    let (_server_write, client_read) = tokio::io::duplex(8192);
    let client = Client::from_streams(
        crate::ClientMode::CodingAgent,
        client_read,
        client_write,
        temp.path().to_owned(),
    )
    .unwrap();
    *client.inner.child.lock() = Some(process);
    client.spawn_child_exit_watcher();

    let pending = client.ping(None).await;
    let later = client.ping(None).await;
    // The foreign reaper released this PID. Drop the non-kill-on-drop handle
    // without asking force_stop to signal a potentially recycled PID.
    drop(client.inner.child.lock().take());
    client.force_stop();

    assert!(
        matches!(&pending, Err(error)
            if *error.kind() == ErrorKind::Protocol(ProtocolErrorKind::RequestCancelled)
                && error.to_string().contains("the CLI process exited")),
        "externally reaped child left a request pending: {pending:?}"
    );
    assert!(
        matches!(&later, Err(error) if error.is_transport_failure()),
        "later request did not fail immediately: {later:?}"
    );
}

/// Stopping a running owned stdio runtime closes its stdin and returns once it
/// exits, without waiting out the shutdown timeout, also while the client
/// watches the runtime for an exit of its own.
#[cfg(any(unix, windows))]
#[tokio::test]
async fn stop_returns_once_the_owned_stdio_runtime_exits() {
    let temp = tempfile::tempdir().unwrap();
    let client = start_exiting_runtime(temp.path()).await;
    assert_eq!(client.ping(Some("hello")).await.unwrap().message, "hello");
    assert!(client.pid().is_some());

    let started = Instant::now();
    let stopped = tokio::time::timeout(Duration::from_secs(5), client.stop()).await;

    assert!(
        matches!(stopped, Ok(Ok(()))),
        "stop: {stopped:?} after {} ms",
        started.elapsed().as_millis()
    );
    assert_eq!(client.pid(), None);
}

/// Once an owned stdio runtime has exited, the client does not reap it, so
/// `pid()` keeps naming the process that stop or force stop still has to
/// contain. Stop then reaps it and `pid()` becomes `None`.
#[cfg(any(unix, windows))]
#[tokio::test]
async fn pid_stays_until_stop_once_the_owned_stdio_runtime_exits() {
    for trigger in ["exit:none", "exit:held"] {
        let temp = tempfile::tempdir().unwrap();
        let client = start_exiting_runtime(temp.path()).await;
        let pid = client.pid().expect("owned runtime PID");

        let _ = client.ping(Some(trigger)).await;
        // The exit watcher holds the only other reference to the child until
        // it has observed the exit and finished acting on it.
        while Arc::strong_count(&client.inner.child) > 1 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        // Windows has no zombie to pin, so only Unix keeps the exited ID.
        #[cfg(unix)]
        assert_eq!(client.pid(), Some(pid), "{trigger}: pid() dropped early");
        #[cfg(not(unix))]
        let _ = pid;

        let _ = client.stop().await;
        assert_eq!(client.pid(), None, "{trigger}: stop left the runtime");
    }
}

/// A child that reports readiness, then idles without writing to its piped
/// stdout until it is killed, so EOF on that pipe means the process exited.
#[cfg(any(unix, windows))]
fn test_child_command(temp: &Path, ready: &Path) -> Command {
    let mut command = build_command(
        Path::new("node"),
        &ClientOptions::new(crate::ClientMode::CodingAgent)
            .into_startup()
            .unwrap(),
        temp,
    );
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
        .args([
            "-e",
            r#"
                const fs = require("node:fs");
                fs.writeFileSync(process.env.READY, "ready");
                setInterval(() => {}, 1 << 30);
                "#,
        ])
        .env("READY", ready)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    command
}

#[cfg(any(unix, windows))]
async fn wait_for_test_child(ready: &Path) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while !ready.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "child did not report readiness"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Waits for EOF on the child's stdout, which arrives only once the process
/// has exited. A child nobody killed never exits; the test timeout reports it.
#[cfg(any(unix, windows))]
async fn assert_test_child_killed(mut stdout: tokio::process::ChildStdout) {
    let mut output = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut stdout, &mut output)
        .await
        .expect("read child stdout");
    assert!(
        output.is_empty(),
        "test child wrote to stdout: {}",
        String::from_utf8_lossy(&output)
    );
}

fn client_with_list_models_handler(handler: Arc<dyn ListModelsHandler>) -> Client {
    Client {
        ahp_host_sessions: None,
        request_handler: None,
        foreground_callback: None,
        inner: Arc::new(ClientInner {
            notification_handlers: Arc::default(),
            ahp_host_callbacks: Arc::new(ahp_host::ExitCallbacks::default()),
            ahp_host_sessions: std::sync::Weak::<ahp_host::HostSessions>::new(),
            child: Arc::new(parking_lot::Mutex::new(None)),
            owns_stdio: false,
            force_stop_requested: tokio_util::sync::CancellationToken::new(),
            session_subscriptions: subscription::SubscriptionRegistry::default(),
            stop_child_watch: tokio_util::sync::CancellationToken::new(),
            #[cfg(feature = "in-process")]
            ffi_host: parking_lot::Mutex::new(None),
            rpc: {
                let (req_tx, _req_rx) = mpsc::unbounded_channel();
                let (notif_tx, _notif_rx) = mpsc::unbounded_channel();
                let (read_pipe, _write_pipe) = tokio::io::duplex(64);
                let (_unused_read, write_pipe) = tokio::io::duplex(64);
                JsonRpcClient::new(write_pipe, read_pipe, notif_tx, req_tx)
            },
            runtime_handle: tokio::runtime::Handle::current(),
            cwd: PathBuf::from("."),
            request_rx: parking_lot::Mutex::new(None),
            router: router::SessionRouter::new(),
            github_token_registry: Arc::new(github_token::GitHubTokenRegistry::new()),
            negotiated_protocol_version: OnceLock::new(),
            #[cfg(all(feature = "local-runtime", copilot_cli_host))]
            attachment_model_selection_catalog: OnceLock::new(),
            state: parking_lot::Mutex::new(ConnectionState::Connected),
            lifecycle_tx: broadcast::channel(16).0.downgrade(),
            extension_host_state: Arc::default(),
            auth_changes: Arc::default(),
            on_list_models: Some(handler),
            models_cache: parking_lot::Mutex::default(),
            session_fs_configured: false,
            session_fs_sqlite_declared: false,
            session_fs_binary_declared: false,
            session_fs_read_file_range_declared: false,
            session_fs_provider_resolver: OnceLock::new(),
            handoff_progress: Arc::new(OnceLock::new()),
            llm_inference: OnceLock::new(),
            extension_launch_provider: Arc::new(
                extension_launch_provider::ExtensionLaunchProviderDispatcher::new(None),
            ),
            installation_confirmation: Arc::new(
                installation_confirmation::InstallationConfirmationDispatcher::new(),
            ),
            shell_authentication_requests:
                shell_authentication::PendingShellAuthenticationRequests::default(),
            #[cfg(feature = "local-runtime")]
            send_admissions: cli_host::PendingSendAdmissions::default(),
            entra_token: Arc::new(entra::EntraTokenDispatcher::new(None)),
            on_github_telemetry: None,
            on_get_trace_context: None,
            effective_connection_token: None,
            mode: ClientMode::CodingAgent,
            client_info: None,
            entra: None,
            github_oauth: OnceLock::new(),
            startup_timings: OnceLock::new(),
        }),
    }
}

async fn wait_for_pending_session_registration(client: &Client) {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(1);
    while client.inner.router.session_ids().is_empty() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "session was not registered"
        );
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

// Copyright (c) Microsoft Corporation. All rights reserved.

#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod fake_runtime;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use copilot_sdk::rpc::{DecisionErrorKind, DecisionModelInfo, DecisionsAskRequest, Model};
use copilot_sdk::{
    Client, ClientMode, ClientOptions, CreateSessionOptions, ErrorKind, ListModelsHandler,
};
use fake_runtime::{WAIT, read_frame, write_frame};
use serde_json::json;
use tokio::io::{AsyncRead, AsyncWrite, duplex};
use tokio::time::timeout;

#[tokio::test]
async fn describe_client_catalog_preserves_raw_capi_model_descriptions() {
    let raw_model = json!({
        "id": "catalog-model",
        "name": "Catalog model",
        "preview": true,
        "billing": {
            "token_prices": {
                "batch_size": 1_000_000,
                "default": {
                    "input_price": 500,
                    "output_price": 2500,
                    "cache_read_price": 50,
                    "max_prompt_tokens": 200_000
                },
                "long_context": {
                    "input_price": 1000,
                    "output_price": 5000,
                    "cache_read_price": 100,
                    "max_prompt_tokens": 936_000
                }
            }
        },
        "capabilities": {
            "supports": {
                "tool_calls": true,
                "parallel_tool_calls": false,
                "reasoning_effort": ["low", "high"]
            },
            "limits": {
                "max_context_window_tokens": 1_000_000,
                "max_prompt_tokens": 936_000,
                "max_output_tokens": 64_000
            }
        }
    });
    let (client_write, mut reader) = duplex(8192);
    let (mut writer, client_read) = duplex(8192);
    let client = Client::from_streams(
        ClientMode::CodingAgent,
        client_read,
        client_write,
        env!("CARGO_MANIFEST_DIR").into(),
    )
    .unwrap();
    let wire_model = raw_model.clone();
    let peer = async move {
        let create = read_frame(&mut reader).await;
        assert_eq!(create["method"], "session.create");
        let session_id = create["params"]["sessionId"].clone();
        write_frame(
            &mut writer,
            json!({
                "jsonrpc": "2.0", "id": create["id"],
                "result": { "sessionId": session_id }
            }),
        )
        .await;

        let describe = read_frame(&mut reader).await;
        assert_eq!(describe["method"], "session.model.describeClientCatalog");
        assert_eq!(describe["params"], json!({ "sessionId": session_id }));
        write_frame(
            &mut writer,
            json!({
                "jsonrpc": "2.0", "id": describe["id"],
                "result": { "models": [wire_model] }
            }),
        )
        .await;

        let detach = read_frame(&mut reader).await;
        assert_eq!(detach["method"], "session.detach");
        assert_eq!(detach["params"], json!({ "sessionId": session_id }));
        write_frame(
            &mut writer,
            json!({
                "jsonrpc": "2.0", "id": detach["id"],
                "result": { "success": true }
            }),
        )
        .await;
        (reader, writer)
    };
    let request = async {
        let session = client
            .create_session(CreateSessionOptions::default())
            .await
            .unwrap();
        let result = client
            .call(
                "session.model.describeClientCatalog",
                Some(json!({"sessionId": session.id().as_str()})),
            )
            .await;
        let stopped = client.stop().await;
        (result, stopped)
    };
    let (_peer, (result, stopped)) = timeout(WAIT, async { tokio::join!(peer, request) })
        .await
        .expect("catalog request and SDK shutdown must finish with the peer connected");
    stopped.unwrap();
    let model = result.unwrap()["models"][0].clone();
    assert_eq!(model, raw_model);
}

fn stream_client() -> (Client, tokio::io::DuplexStream, tokio::io::DuplexStream) {
    let (client_write, reader) = duplex(8192);
    let (writer, client_read) = duplex(8192);
    let client = Client::from_streams(
        ClientMode::CodingAgent,
        client_read,
        client_write,
        env!("CARGO_MANIFEST_DIR").into(),
    )
    .unwrap();
    (client, reader, writer)
}

/// Answers one `models.list` request, then a `status.get` sentinel, so a
/// second `models.list` request fails the test.
async fn serve_one_catalog_then_sentinel(
    reader: &mut (impl AsyncRead + Unpin),
    writer: &mut (impl AsyncWrite + Unpin),
) {
    let list = read_frame(reader).await;
    assert_eq!(list["method"], "models.list");
    write_frame(
        writer,
        json!({
            "jsonrpc": "2.0", "id": list["id"],
            "result": {
                "models": [{
                    "id": "chat-model",
                    "name": "Chat model",
                    "capabilities": {
                        "supports": {},
                        "limits": { "max_context_window_tokens": 128_000 }
                    }
                }],
                "decisionModels": [{
                    "id": "decision-model",
                    "name": "Decision model",
                    "isDefault": true,
                    "supportsRefusals": false,
                    "limits": {
                        "contextPlusQuestionTokens": 32_768,
                        "maxJsonDepth": 8,
                        "maxLevels": 10,
                        "maxOptions": 20,
                        "maxQuestions": 16,
                        "maxRequestBytes": 65_536,
                        "minLevels": 2,
                        "minOptions": 2
                    }
                }]
            }
        }),
    )
    .await;

    let sentinel = read_frame(reader).await;
    assert_eq!(sentinel["method"], "status.get");
    write_frame(
        writer,
        json!({ "jsonrpc": "2.0", "id": sentinel["id"], "result": {} }),
    )
    .await;
}

fn model_ids(models: &[Model]) -> Vec<&str> {
    models.iter().map(|model| model.id.as_str()).collect()
}

fn decision_model_ids(models: &[DecisionModelInfo]) -> Vec<&str> {
    models.iter().map(|model| model.id.as_str()).collect()
}

#[tokio::test]
async fn list_decision_models_shares_one_models_list_fetch_with_list_models() {
    let (client, mut reader, mut writer) = stream_client();
    let peer = async move {
        serve_one_catalog_then_sentinel(&mut reader, &mut writer).await;
        (reader, writer)
    };
    let requests = async {
        let decision_models = client.list_decision_models().await.unwrap();
        let models = client.list_models().await.unwrap();
        client.call("status.get", Some(json!({}))).await.unwrap();
        (decision_models, models)
    };
    let (_peer, (decision_models, models)) = timeout(WAIT, async { tokio::join!(peer, requests) })
        .await
        .expect("model listing must finish with the peer connected");

    assert_eq!(decision_model_ids(&decision_models), ["decision-model"]);
    assert!(decision_models[0].is_default);
    assert_eq!(
        decision_models[0].limits.context_plus_question_tokens,
        Some(32_768)
    );
    assert_eq!(model_ids(&models), ["chat-model"]);
}

/// A [`ListModelsHandler`] returning one model after optionally listing
/// decision models on the client it serves.
struct CustomModels {
    client: Mutex<Option<Client>>,
    list_decision_models: bool,
    decision_models_seen: Mutex<Vec<String>>,
    calls: AtomicUsize,
}

#[async_trait]
impl ListModelsHandler for CustomModels {
    async fn list_models(&self) -> copilot_sdk::Result<Vec<Model>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.list_decision_models {
            let client = self.client.lock().unwrap().clone().unwrap();
            let decision_models = client.list_decision_models().await?;
            *self.decision_models_seen.lock().unwrap() = decision_model_ids(&decision_models)
                .into_iter()
                .map(String::from)
                .collect();
        }
        Ok(vec![Model {
            id: "handler-model".into(),
            name: "Handler model".into(),
            ..Default::default()
        }])
    }
}

async fn client_with_custom_models(
    list_decision_models: bool,
) -> (Client, Arc<CustomModels>, fake_runtime::FakeRuntime) {
    let handler = Arc::new(CustomModels {
        client: Mutex::new(None),
        list_decision_models,
        decision_models_seen: Mutex::default(),
        calls: AtomicUsize::new(0),
    });
    let shared = Arc::clone(&handler);
    let (client, runtime) = fake_runtime::start(
        ClientOptions::new(ClientMode::CodingAgent)
            .with_models(|group| group.with_list_models_handler(SharedHandler(shared))),
        vec![],
    )
    .await;
    let client = client.unwrap();
    *handler.client.lock().unwrap() = Some(client.clone());
    (client, handler, runtime)
}

struct SharedHandler(Arc<CustomModels>);

#[async_trait]
impl ListModelsHandler for SharedHandler {
    async fn list_models(&self) -> copilot_sdk::Result<Vec<Model>> {
        self.0.list_models().await
    }
}

#[tokio::test]
async fn list_models_handler_can_list_decision_models_on_its_client() {
    let (client, handler, mut runtime) = client_with_custom_models(true).await;
    let peer = async {
        serve_one_catalog_then_sentinel(&mut runtime.reader, &mut runtime.writer).await;
    };
    let requests = async {
        let models = client.list_models().await.unwrap();
        let decision_models = client.list_decision_models().await.unwrap();
        client.call("status.get", Some(json!({}))).await.unwrap();
        (models, decision_models)
    };
    let ((), (models, decision_models)) = timeout(WAIT, async { tokio::join!(peer, requests) })
        .await
        .expect("a handler listing decision models must not deadlock list_models");
    handler.client.lock().unwrap().take();
    client.force_stop();

    assert_eq!(model_ids(&models), ["handler-model"]);
    assert_eq!(
        *handler.decision_models_seen.lock().unwrap(),
        ["decision-model"]
    );
    assert_eq!(decision_model_ids(&decision_models), ["decision-model"]);
}

#[tokio::test]
async fn list_decision_models_does_not_replace_custom_handler_models() {
    let (client, handler, mut runtime) = client_with_custom_models(false).await;
    let peer = async {
        serve_one_catalog_then_sentinel(&mut runtime.reader, &mut runtime.writer).await;
    };
    let requests = async {
        let decision_models = client.list_decision_models().await.unwrap();
        let models = client.list_models().await.unwrap();
        let cached = client.list_models().await.unwrap();
        client.call("status.get", Some(json!({}))).await.unwrap();
        (decision_models, models, cached)
    };
    let ((), (decision_models, models, cached)) =
        timeout(WAIT, async { tokio::join!(peer, requests) })
            .await
            .expect("model listing must finish with the peer connected");
    handler.client.lock().unwrap().take();
    client.force_stop();

    assert_eq!(decision_model_ids(&decision_models), ["decision-model"]);
    assert_eq!(model_ids(&models), ["handler-model"]);
    assert_eq!(model_ids(&cached), ["handler-model"]);
    assert_eq!(handler.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn decisions_ask_maps_decision_error_data_to_decision_error() {
    let (client, mut reader, mut writer) = stream_client();
    let peer = async move {
        let ask = read_frame(&mut reader).await;
        assert_eq!(ask["method"], "decisions.ask");
        assert_eq!(ask["params"]["model"], "missing-model");
        write_frame(
            &mut writer,
            json!({
                "jsonrpc": "2.0", "id": ask["id"],
                "error": {
                    "code": -32603,
                    "message": "No decision model",
                    "data": { "kind": "noModel", "statusCode": 400 }
                }
            }),
        )
        .await;
        (reader, writer)
    };
    let request: DecisionsAskRequest = serde_json::from_value(json!({
        "model": "missing-model",
        "context": { "kind": "text", "text": "Is this a question?" },
        "questions": [{
            "kind": "boolean",
            "name": "isQuestion",
            "instructions": "Answer yes when the context asks a question."
        }]
    }))
    .unwrap();
    let (_peer, result) = timeout(WAIT, async {
        tokio::join!(peer, client.decisions().ask(request))
    })
    .await
    .expect("decisions.ask must finish with the peer connected");

    let error = result.unwrap_err();
    assert_eq!(
        error.kind(),
        &ErrorKind::Decision(DecisionErrorKind::NoModel)
    );
    let decision = error.decision_error().expect("typed decision error");
    assert_eq!(decision.data().status_code, Some(400));
    assert_eq!(decision.message(), "No decision model");
}

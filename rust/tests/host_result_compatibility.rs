#![cfg(test)]

use copilot_sdk::rpc::{HostReadyRequest, HostStartResult};

#[test]
fn host_results_preserve_existing_construction_and_patterns() {
    let HostStartResult {
        environment_id: _,
        host_id: _,
        pid: _,
        token: _,
        url: _,
    } = HostStartResult {
        environment_id: None,
        host_id: "host".into(),
        pid: None,
        token: Some("secret".into()),
        url: Some("ws://127.0.0.1:12345".into()),
    };
    let HostReadyRequest {
        address: _,
        environment_id: _,
        token: _,
    } = HostReadyRequest {
        address: Some("ws://127.0.0.1:12345".into()),
        environment_id: Some("environment".into()),
        token: Some("secret".into()),
    };
}

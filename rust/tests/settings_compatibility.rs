#![cfg(test)]
#![allow(clippy::unwrap_used)]

use copilot_sdk::rpc::{
    UserSettingsLoadRepoRequest, UserSettingsLoadRepoResult, UserSettingsLoadRepoResultDetails,
};
use serde_json::json;

#[test]
fn repository_settings_keep_legacy_struct_literals() {
    let request = UserSettingsLoadRepoRequest {
        context: None,
        repo_root: "/repo".into(),
    };
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({"repoRoot": "/repo"}),
    );

    let result = UserSettingsLoadRepoResult {
        settings: Some([("example".into(), json!("value"))].into_iter().collect()),
        warning: Some("warning".into()),
    };
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({"settings": {"example": "value"}, "warning": "warning"}),
    );
    let UserSettingsLoadRepoResult {
        settings: _,
        warning: _,
    } = result;
}

#[test]
fn repository_settings_details_keep_hook_sources() {
    let details: UserSettingsLoadRepoResultDetails = serde_json::from_value(json!({
        "hookSources": {
            "directories": ["/repo/.github/hooks"],
            "hasInlineHooks": true
        }
    }))
    .unwrap();
    let sources = details.hook_sources.unwrap();
    assert_eq!(sources.directories, ["/repo/.github/hooks"]);
    assert!(sources.has_inline_hooks);
}

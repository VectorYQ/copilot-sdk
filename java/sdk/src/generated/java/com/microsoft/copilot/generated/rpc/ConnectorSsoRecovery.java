/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Account-wide SSO recovery; hosts may offer browser SSO and sign-in or an authorized replacement token.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum ConnectorSsoRecovery {
    /** The {@code authorize_token} variant. */
    AUTHORIZE_TOKEN("authorize_token");

    private final String value;
    ConnectorSsoRecovery(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ConnectorSsoRecovery fromValue(String value) {
        for (ConnectorSsoRecovery v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ConnectorSsoRecovery value: " + value);
    }
}

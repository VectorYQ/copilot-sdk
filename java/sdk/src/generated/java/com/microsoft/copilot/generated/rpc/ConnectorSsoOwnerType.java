/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Type of Copilot license owner requiring SSO.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum ConnectorSsoOwnerType {
    /** The {@code organization} variant. */
    ORGANIZATION("organization"),
    /** The {@code enterprise} variant. */
    ENTERPRISE("enterprise");

    private final String value;
    ConnectorSsoOwnerType(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ConnectorSsoOwnerType fromValue(String value) {
        for (ConnectorSsoOwnerType v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ConnectorSsoOwnerType value: " + value);
    }
}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * How an unmet sandbox requirement can be fixed.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum SandboxRequirementFix {
    /** The {@code install} variant. */
    INSTALL("install"),
    /** The {@code manual} variant. */
    MANUAL("manual"),
    /** The {@code none} variant. */
    NONE("none");

    private final String value;
    SandboxRequirementFix(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SandboxRequirementFix fromValue(String value) {
        for (SandboxRequirementFix v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SandboxRequirementFix value: " + value);
    }
}

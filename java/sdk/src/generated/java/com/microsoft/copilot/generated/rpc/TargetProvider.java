/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * The forge that hosts a target.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum TargetProvider {
    /** The {@code github} variant. */
    GITHUB("github"),
    /** The {@code azure_devops} variant. */
    AZURE_DEVOPS("azure_devops"),
    /** The {@code other} variant. */
    OTHER("other");

    private final String value;
    TargetProvider(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static TargetProvider fromValue(String value) {
        for (TargetProvider v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown TargetProvider value: " + value);
    }
}

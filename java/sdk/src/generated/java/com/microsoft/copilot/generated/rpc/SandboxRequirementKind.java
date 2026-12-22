/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * The kind of host dependency a sandbox requirement describes.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum SandboxRequirementKind {
    /** The {@code package} variant. */
    PACKAGE("package"),
    /** The {@code version} variant. */
    VERSION("version"),
    /** The {@code capability} variant. */
    CAPABILITY("capability"),
    /** The {@code device} variant. */
    DEVICE("device");

    private final String value;
    SandboxRequirementKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SandboxRequirementKind fromValue(String value) {
        for (SandboxRequirementKind v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SandboxRequirementKind value: " + value);
    }
}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Extension preference, independent of workspace readiness.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ExtensionHostMode {
    /** The {@code disabled} variant. */
    DISABLED("disabled"),
    /** The {@code load_only} variant. */
    LOAD_ONLY("load_only"),
    /** The {@code load_and_augment} variant. */
    LOAD_AND_AUGMENT("load_and_augment");

    private final String value;
    ExtensionHostMode(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ExtensionHostMode fromValue(String value) {
        for (ExtensionHostMode v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ExtensionHostMode value: " + value);
    }
}

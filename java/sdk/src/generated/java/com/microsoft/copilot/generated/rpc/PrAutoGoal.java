/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Target completion goal for a runtime-owned pull request automation controller.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum PrAutoGoal {
    /** The {@code green} variant. */
    GREEN("green"),
    /** The {@code merge} variant. */
    MERGE("merge"),
    /** The {@code changed} variant. */
    CHANGED("changed");

    private final String value;
    PrAutoGoal(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static PrAutoGoal fromValue(String value) {
        for (PrAutoGoal v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown PrAutoGoal value: " + value);
    }
}

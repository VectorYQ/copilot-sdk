/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Runtime OS target used to resolve sandbox platform filesystem overrides.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SandboxExecutionTarget {
    /** The {@code windows} variant. */
    WINDOWS("windows"),
    /** The {@code linux} variant. */
    LINUX("linux"),
    /** The {@code macos} variant. */
    MACOS("macos");

    private final String value;
    SandboxExecutionTarget(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SandboxExecutionTarget fromValue(String value) {
        for (SandboxExecutionTarget v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SandboxExecutionTarget value: " + value);
    }
}

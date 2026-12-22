/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Authored filesystem branch targeted by a sparse sandbox path edit.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SandboxPathBranch {
    /** The {@code common} variant. */
    COMMON("common"),
    /** The {@code windows} variant. */
    WINDOWS("windows"),
    /** The {@code linux} variant. */
    LINUX("linux"),
    /** The {@code macos} variant. */
    MACOS("macos");

    private final String value;
    SandboxPathBranch(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SandboxPathBranch fromValue(String value) {
        for (SandboxPathBranch v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SandboxPathBranch value: " + value);
    }
}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Filesystem path list targeted by a sparse sandbox path edit.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SandboxPathListKey {
    /** The {@code readwritePaths} variant. */
    READWRITEPATHS("readwritePaths"),
    /** The {@code readonlyPaths} variant. */
    READONLYPATHS("readonlyPaths"),
    /** The {@code deniedPaths} variant. */
    DENIEDPATHS("deniedPaths"),
    /** The {@code enumeratePaths} variant. */
    ENUMERATEPATHS("enumeratePaths");

    private final String value;
    SandboxPathListKey(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SandboxPathListKey fromValue(String value) {
        for (SandboxPathListKey v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SandboxPathListKey value: " + value);
    }
}

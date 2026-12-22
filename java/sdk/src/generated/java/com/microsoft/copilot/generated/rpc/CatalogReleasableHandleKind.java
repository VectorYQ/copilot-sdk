/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Kind of unconsumed catalog handle to discard.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CatalogReleasableHandleKind {
    /** The {@code candidate} variant. */
    CANDIDATE("candidate"),
    /** The {@code plan} variant. */
    PLAN("plan");

    private final String value;
    CatalogReleasableHandleKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CatalogReleasableHandleKind fromValue(String value) {
        for (CatalogReleasableHandleKind v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown CatalogReleasableHandleKind value: " + value);
    }
}

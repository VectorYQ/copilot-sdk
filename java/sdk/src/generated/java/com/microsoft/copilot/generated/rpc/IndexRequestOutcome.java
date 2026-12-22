/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Outcome of asking for the session's repository to be indexed.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum IndexRequestOutcome {
    /** The {@code queued} variant. */
    QUEUED("queued"),
    /** The {@code alreadyIndexed} variant. */
    ALREADYINDEXED("alreadyIndexed"),
    /** The {@code notIndexable} variant. */
    NOTINDEXABLE("notIndexable"),
    /** The {@code refused} variant. */
    REFUSED("refused"),
    /** The {@code unavailable} variant. */
    UNAVAILABLE("unavailable"),
    /** The {@code noRepository} variant. */
    NOREPOSITORY("noRepository");

    private final String value;
    IndexRequestOutcome(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static IndexRequestOutcome fromValue(String value) {
        for (IndexRequestOutcome v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown IndexRequestOutcome value: " + value);
    }
}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Why a decisions request failed.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class DecisionErrorKind {
    /** The {@code notEnabled} variant. */
    public static final DecisionErrorKind NOTENABLED = new DecisionErrorKind("notEnabled");
    /** The {@code noModel} variant. */
    public static final DecisionErrorKind NOMODEL = new DecisionErrorKind("noModel");
    /** The {@code unauthenticated} variant. */
    public static final DecisionErrorKind UNAUTHENTICATED = new DecisionErrorKind("unauthenticated");
    /** The {@code invalidRequest} variant. */
    public static final DecisionErrorKind INVALIDREQUEST = new DecisionErrorKind("invalidRequest");
    /** The {@code tooLarge} variant. */
    public static final DecisionErrorKind TOOLARGE = new DecisionErrorKind("tooLarge");
    /** The {@code upstreamProtocol} variant. */
    public static final DecisionErrorKind UPSTREAMPROTOCOL = new DecisionErrorKind("upstreamProtocol");
    /** The {@code rateLimited} variant. */
    public static final DecisionErrorKind RATELIMITED = new DecisionErrorKind("rateLimited");
    /** The {@code timeout} variant. */
    public static final DecisionErrorKind TIMEOUT = new DecisionErrorKind("timeout");
    /** The {@code unavailable} variant. */
    public static final DecisionErrorKind UNAVAILABLE = new DecisionErrorKind("unavailable");
    /** The {@code overloaded} variant. */
    public static final DecisionErrorKind OVERLOADED = new DecisionErrorKind("overloaded");

    private final String value;
    private DecisionErrorKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static DecisionErrorKind fromValue(String value) {
        if (value == null) return null;
        if (value.isEmpty() || value.codePoints().anyMatch(c -> Character.isWhitespace(c) || Character.isISOControl(c)))
            throw new IllegalArgumentException("DecisionErrorKind requires a non-empty identifier");
        for (DecisionErrorKind v : values()) {
            if (v.value.equals(value)) return v;
        }
        return new DecisionErrorKind(value);
    }
    /** Returns the known values. @return known values */
    public static DecisionErrorKind[] values() { return new DecisionErrorKind[] { NOTENABLED, NOMODEL, UNAUTHENTICATED, INVALIDREQUEST, TOOLARGE, UPSTREAMPROTOCOL, RATELIMITED, TIMEOUT, UNAVAILABLE, OVERLOADED }; }
    @Override public boolean equals(Object other) { return other instanceof DecisionErrorKind v && value.equals(v.value); }
    @Override public int hashCode() { return value.hashCode(); }
    @Override public String toString() { return value; }
}

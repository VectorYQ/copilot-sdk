/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

/**
 * Extensible model service tier. A tier the runtime does not recognize is kept as the session preference, but requests use the standard tier and the session emits a `service_tier_unsupported` warning.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServiceTier {
    /** The {@code default} variant. */
    public static final ServiceTier DEFAULT = new ServiceTier("default");
    /** The {@code flex} variant. */
    public static final ServiceTier FLEX = new ServiceTier("flex");

    private final String value;
    private ServiceTier(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ServiceTier fromValue(String value) {
        if (value == null) return null;
        if (value.isEmpty() || value.codePoints().anyMatch(c -> Character.isWhitespace(c) || Character.isISOControl(c)))
            throw new IllegalArgumentException("ServiceTier requires a non-empty identifier");
        for (ServiceTier v : values()) {
            if (v.value.equals(value)) return v;
        }
        return new ServiceTier(value);
    }
    /** Returns the known values. @return known values */
    public static ServiceTier[] values() { return new ServiceTier[] { DEFAULT, FLEX }; }
    @Override public boolean equals(Object other) { return other instanceof ServiceTier v && value.equals(v.value); }
    @Override public int hashCode() { return value.hashCode(); }
    @Override public String toString() { return value; }
}

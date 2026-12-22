/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Execution accounting and autonomous continuation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionOpenExecutionOptions(
    /** Default maximum logical model turns per request. Zero permits no model turns. Needing another turn after the limit is an error. */
    @JsonProperty("maxToolTurns") Long maxToolTurns,
    /** Whether auto-mode continuation is enabled. */
    @JsonProperty("continueOnAutoMode") Boolean continueOnAutoMode,
    /** Initial session limits. */
    @JsonProperty("limits") SessionLimitsConfig limits,
    /** Autopilot policy. Defaults to runtime-owned continuation with at most five automatic continuations. Does not change the session mode. */
    @JsonProperty("autopilot") AutopilotOptions autopilot
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionOpenExecutionOptions {}

    /**
     * Returns a named builder.
     * @return a new builder
     * @since 2.0.0
     */
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    public static final class Builder {
        private Builder() {}
        private Long maxToolTurns;
        private Boolean continueOnAutoMode;
        private SessionLimitsConfig limits;
        private AutopilotOptions autopilot;

        /**
         * Sets the {@code maxToolTurns} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder maxToolTurns(Long value) {
            this.maxToolTurns = value;
            return this;
        }

        /**
         * Sets the {@code continueOnAutoMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder continueOnAutoMode(Boolean value) {
            this.continueOnAutoMode = value;
            return this;
        }

        /**
         * Sets the {@code limits} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder limits(SessionLimitsConfig value) {
            this.limits = value;
            return this;
        }

        /**
         * Sets the {@code autopilot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder autopilot(AutopilotOptions value) {
            this.autopilot = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionOpenExecutionOptions build() {
            return new SessionOpenExecutionOptions(maxToolTurns, continueOnAutoMode, limits, autopilot);
        }
    }
}

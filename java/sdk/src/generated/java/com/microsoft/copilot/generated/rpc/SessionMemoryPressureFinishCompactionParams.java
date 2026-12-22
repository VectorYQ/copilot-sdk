/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;

/**
 * Outcome of an emergency compaction attempt that `memoryPressure.respond` started.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMemoryPressureFinishCompactionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Attempt that `memoryPressure.respond` returned. */
    @JsonProperty("attempt") Long attempt,
    /** How the attempt ended. */
    @JsonProperty("outcome") MemoryPressureCompactionOutcome outcome,
    /** Why the attempt failed. Allowed only with a `failure` outcome. */
    @JsonProperty("failureKind") MemoryPressureFailureKind failureKind
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionMemoryPressureFinishCompactionParams {}

    /**
     * Returns a named builder.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private String sessionId;
        private Long attempt;
        private MemoryPressureCompactionOutcome outcome;
        private MemoryPressureFailureKind failureKind;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code attempt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder attempt(Long value) {
            this.attempt = value;
            return this;
        }

        /**
         * Sets the {@code outcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outcome(MemoryPressureCompactionOutcome value) {
            this.outcome = value;
            return this;
        }

        /**
         * Sets the {@code failureKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder failureKind(MemoryPressureFailureKind value) {
            this.failureKind = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMemoryPressureFinishCompactionParams build() {
            if (attempt == null) throw new IllegalStateException("Missing required property: attempt");
            if (outcome == null) throw new IllegalStateException("Missing required property: outcome");
            return new SessionMemoryPressureFinishCompactionParams(sessionId, attempt, outcome, failureKind);
        }
    }
}

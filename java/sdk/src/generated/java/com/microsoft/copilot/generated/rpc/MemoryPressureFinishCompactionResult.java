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
 * Result of finishing an emergency compaction attempt.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record MemoryPressureFinishCompactionResult(
    /** Outcome the session's governor recorded. */
    @JsonProperty("recordedOutcome") MemoryPressureRecordedOutcome recordedOutcome
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    MemoryPressureFinishCompactionResult {}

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
        private MemoryPressureRecordedOutcome recordedOutcome;

        /**
         * Sets the {@code recordedOutcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder recordedOutcome(MemoryPressureRecordedOutcome value) {
            this.recordedOutcome = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public MemoryPressureFinishCompactionResult build() {
            if (recordedOutcome == null) throw new IllegalStateException("Missing required property: recordedOutcome");
            return new MemoryPressureFinishCompactionResult(recordedOutcome);
        }
    }
}

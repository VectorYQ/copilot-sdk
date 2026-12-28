/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record WorkflowPauseCheckpointResult(
    /** Whether this execution attempt must pause or may continue. */
    @JsonProperty("action") WorkflowPauseCheckpointAction action
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private WorkflowPauseCheckpointAction action;

        /**
         * Sets the {@code action} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder action(WorkflowPauseCheckpointAction value) {
            this.action = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public WorkflowPauseCheckpointResult build() {
            return new WorkflowPauseCheckpointResult(WireJson.required(action, "action"));
        }
    }
}

/**
 * Action the runtime selected for a durable workflow pause checkpoint.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum WorkflowPauseCheckpointAction {
    /** The {@code continue} variant. */
    CONTINUE("continue"),
    /** The {@code pause} variant. */
    PAUSE("pause");

    private final String value;
    WorkflowPauseCheckpointAction(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static WorkflowPauseCheckpointAction fromValue(String value) {
        return WireJson.enumValue(values(), WorkflowPauseCheckpointAction::getValue, value, "WorkflowPauseCheckpointAction");
    }
}

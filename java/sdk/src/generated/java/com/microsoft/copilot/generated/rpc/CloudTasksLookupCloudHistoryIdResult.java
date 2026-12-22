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
 * Cloud history lookup outcome. This result never opens the mapped task.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CloudTasksLookupCloudHistoryIdResult(
    /** Outcome: task-id, cloud-only, ambiguous, not-found, or unavailable. */
    @JsonProperty("kind") String kind,
    /** Canonical session UUID, or the unchanged input when it is not a UUID. */
    @JsonProperty("sessionId") String sessionId,
    /** Unique mapped task identifier when the outcome is task-id. */
    @JsonProperty("taskId") String taskId,
    /** Failure detail when cloud history is unavailable. */
    @JsonProperty("diagnostic") String diagnostic
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CloudTasksLookupCloudHistoryIdResult {}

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
        private String kind;
        private String sessionId;
        private String taskId;
        private String diagnostic;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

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
         * Sets the {@code taskId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder taskId(String value) {
            this.taskId = value;
            return this;
        }

        /**
         * Sets the {@code diagnostic} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder diagnostic(String value) {
            this.diagnostic = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CloudTasksLookupCloudHistoryIdResult build() {
            if (kind == null) throw new IllegalStateException("Missing required property: kind");
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            return new CloudTasksLookupCloudHistoryIdResult(kind, sessionId, taskId, diagnostic);
        }
    }
}

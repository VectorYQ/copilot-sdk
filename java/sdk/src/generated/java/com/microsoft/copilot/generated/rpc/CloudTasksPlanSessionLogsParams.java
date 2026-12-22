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
import java.util.List;

/**
 * Selects the recorded sessions a host will read for a remote task.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CloudTasksPlanSessionLogsParams(
    /** Service-owned task record, or null when the task lookup produced no record. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("task") Object task,
    /** Explicit session order. An empty list falls back to the task's sessions. */
    @JsonProperty("sessionIds") List<String> sessionIds,
    /** Remote resource identifier included in the diagnostic result. */
    @JsonProperty("resourceId") String resourceId
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CloudTasksPlanSessionLogsParams {}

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
        private Object task;
        private boolean $presence0;
        private List<String> sessionIds;
        private String resourceId;

        /**
         * Sets the {@code task} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder task(Object value) {
            this.task = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code sessionIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionIds(List<String> value) {
            this.sessionIds = value;
            return this;
        }

        /**
         * Sets the {@code resourceId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resourceId(String value) {
            this.resourceId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CloudTasksPlanSessionLogsParams build() {
            if (!$presence0) throw new IllegalStateException("Missing required property: task");
            if (resourceId == null) throw new IllegalStateException("Missing required property: resourceId");
            return new CloudTasksPlanSessionLogsParams(task, sessionIds, resourceId);
        }
    }
}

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
 * Permission decision that a host-side handler settled before the session's permission service ran.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPermissionsRecordPreServiceDecisionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Permission request that the handler decided, including all request-specific fields. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("request") Object request,
    /** Permission result that the handler settled. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("result") Object result,
    /** Source of the decision, such as `delegated_handler` or `managed_policy`. */
    @JsonProperty("decidedBy") String decidedBy,
    /** Permission mode in effect when the request was delegated. */
    @JsonProperty("permissionMode") String permissionMode,
    /** Agent mode in effect when the request was delegated. */
    @JsonProperty("agentMode") String agentMode
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionPermissionsRecordPreServiceDecisionParams {}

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
        private Object request;
        private boolean $presence1;
        private Object result;
        private boolean $presence2;
        private String decidedBy;
        private String permissionMode;
        private String agentMode;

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
         * Sets the {@code request} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder request(Object value) {
            this.request = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder result(Object value) {
            this.result = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code decidedBy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder decidedBy(String value) {
            this.decidedBy = value;
            return this;
        }

        /**
         * Sets the {@code permissionMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder permissionMode(String value) {
            this.permissionMode = value;
            return this;
        }

        /**
         * Sets the {@code agentMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentMode(String value) {
            this.agentMode = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPermissionsRecordPreServiceDecisionParams build() {
            if (!$presence1) throw new IllegalStateException("Missing required property: request");
            if (!$presence2) throw new IllegalStateException("Missing required property: result");
            if (decidedBy == null) throw new IllegalStateException("Missing required property: decidedBy");
            return new SessionPermissionsRecordPreServiceDecisionParams(sessionId, request, result, decidedBy, permissionMode, agentMode);
        }
    }
}

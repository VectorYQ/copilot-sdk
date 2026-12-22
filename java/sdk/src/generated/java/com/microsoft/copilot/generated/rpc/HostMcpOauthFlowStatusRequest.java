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
 * Progress from a specific host-driven MCP OAuth flow.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostMcpOauthFlowStatusRequest(
    /** Canonical native session identifier. */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier of the active host-driven flow. */
    @JsonProperty("flowId") String flowId,
    /** Runtime OAuth flow status. */
    @JsonProperty("status") String status,
    /** Optional explanation for the status. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("message") String message,
    /** Optional serialized flow details. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("payloadJson") String payloadJson
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostMcpOauthFlowStatusRequest {}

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
        private String flowId;
        private String status;
        private String message;
        private boolean $presence3;
        private String payloadJson;
        private boolean $presence4;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder message(String value) {
            this.message = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code payloadJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder payloadJson(String value) {
            this.payloadJson = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostMcpOauthFlowStatusRequest build() {
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            if (flowId == null) throw new IllegalStateException("Missing required property: flowId");
            if (status == null) throw new IllegalStateException("Missing required property: status");
            if (!$presence3) throw new IllegalStateException("Missing required property: message");
            if (!$presence4) throw new IllegalStateException("Missing required property: payloadJson");
            return new HostMcpOauthFlowStatusRequest(sessionId, flowId, status, message, payloadJson);
        }
    }
}

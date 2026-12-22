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
 * An MCP OAuth store operation on the application's registered store.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostMcpOauthStoreRequest(
    /** Canonical native session identifier. */
    @JsonProperty("sessionId") String sessionId,
    /** Application store identifier from the host-driven flow. */
    @JsonProperty("storeId") String storeId,
    /** Store method already selected by the runtime's OAuth store implementation. */
    @JsonProperty("method") String method,
    /** Arguments for that store method. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("args") Object args
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostMcpOauthStoreRequest {}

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
        private String storeId;
        private String method;
        private Object args;
        private boolean $presence3;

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
         * Sets the {@code storeId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder storeId(String value) {
            this.storeId = value;
            return this;
        }

        /**
         * Sets the {@code method} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder method(String value) {
            this.method = value;
            return this;
        }

        /**
         * Sets the {@code args} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder args(Object value) {
            this.args = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostMcpOauthStoreRequest build() {
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            if (storeId == null) throw new IllegalStateException("Missing required property: storeId");
            if (method == null) throw new IllegalStateException("Missing required property: method");
            if (!$presence3) throw new IllegalStateException("Missing required property: args");
            return new HostMcpOauthStoreRequest(sessionId, storeId, method, args);
        }
    }
}

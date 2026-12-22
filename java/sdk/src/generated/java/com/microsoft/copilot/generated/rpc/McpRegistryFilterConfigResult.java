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
 * The configuration with blocked servers removed, and the policy decision for each non-default server.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryFilterConfigResult(
    /** The request configuration without the blocked servers. Other servers and fields are unchanged. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Object config,
    /** Servers that the policy blocked. */
    @JsonProperty("filteredServers") List<McpFilteredServer> filteredServers,
    /** Non-default servers that the policy allowed. */
    @JsonProperty("allowedServers") List<McpAllowedServer> allowedServers,
    /** Log messages from the filter, in order. */
    @JsonProperty("logs") List<McpRegistryPolicyLog> logs
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpRegistryFilterConfigResult {}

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
        private Object config;
        private boolean $presence0;
        private List<McpFilteredServer> filteredServers;
        private List<McpAllowedServer> allowedServers;
        private List<McpRegistryPolicyLog> logs;

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder config(Object value) {
            this.config = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code filteredServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder filteredServers(List<McpFilteredServer> value) {
            this.filteredServers = value;
            return this;
        }

        /**
         * Sets the {@code allowedServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowedServers(List<McpAllowedServer> value) {
            this.allowedServers = value;
            return this;
        }

        /**
         * Sets the {@code logs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder logs(List<McpRegistryPolicyLog> value) {
            this.logs = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryFilterConfigResult build() {
            if (!$presence0) throw new IllegalStateException("Missing required property: config");
            if (filteredServers == null) throw new IllegalStateException("Missing required property: filteredServers");
            if (allowedServers == null) throw new IllegalStateException("Missing required property: allowedServers");
            if (logs == null) throw new IllegalStateException("Missing required property: logs");
            return new McpRegistryFilterConfigResult(config, filteredServers, allowedServers, logs);
        }
    }
}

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
 * The resolved MCP registry policy, its telemetry metadata, and its log messages.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryResolvePolicyResult(
    /** The policy to pass to `mcp.registry.filterConfig`. */
    @JsonProperty("policy") McpRegistryPolicy policy,
    /** True when `authInfo` resolved a non-empty GitHub credential. The credential stays in the runtime. */
    @JsonProperty("hasGitHubToken") Boolean hasGitHubToken,
    /** Number of configured registries, when the policy was fetched. */
    @JsonProperty("registryCount") Long registryCount,
    /** Number of organizations in the policy, when the policy was fetched. */
    @JsonProperty("orgCount") Long orgCount,
    /** Milliseconds the policy resolution took. */
    @JsonProperty("durationMs") Long durationMs,
    /** Error category when the policy fetch failed. */
    @JsonProperty("errorType") String errorType,
    /** HTTP status of a failed policy fetch. */
    @JsonProperty("statusCode") Long statusCode,
    /** Error text when the policy fetch failed. */
    @JsonProperty("errorMessage") String errorMessage,
    /** Log messages from the policy resolution, in order. */
    @JsonProperty("logs") List<McpRegistryPolicyLog> logs
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpRegistryResolvePolicyResult {}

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
        private McpRegistryPolicy policy;
        private Boolean hasGitHubToken;
        private Long registryCount;
        private Long orgCount;
        private Long durationMs;
        private String errorType;
        private Long statusCode;
        private String errorMessage;
        private List<McpRegistryPolicyLog> logs;

        /**
         * Sets the {@code policy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder policy(McpRegistryPolicy value) {
            this.policy = value;
            return this;
        }

        /**
         * Sets the {@code hasGitHubToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hasGitHubToken(Boolean value) {
            this.hasGitHubToken = value;
            return this;
        }

        /**
         * Sets the {@code registryCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder registryCount(Long value) {
            this.registryCount = value;
            return this;
        }

        /**
         * Sets the {@code orgCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder orgCount(Long value) {
            this.orgCount = value;
            return this;
        }

        /**
         * Sets the {@code durationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder durationMs(Long value) {
            this.durationMs = value;
            return this;
        }

        /**
         * Sets the {@code errorType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorType(String value) {
            this.errorType = value;
            return this;
        }

        /**
         * Sets the {@code statusCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder statusCode(Long value) {
            this.statusCode = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorMessage(String value) {
            this.errorMessage = value;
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
        public McpRegistryResolvePolicyResult build() {
            if (policy == null) throw new IllegalStateException("Missing required property: policy");
            if (hasGitHubToken == null) throw new IllegalStateException("Missing required property: hasGitHubToken");
            if (durationMs == null) throw new IllegalStateException("Missing required property: durationMs");
            if (logs == null) throw new IllegalStateException("Missing required property: logs");
            return new McpRegistryResolvePolicyResult(policy, hasGitHubToken, registryCount, orgCount, durationMs, errorType, statusCode, errorMessage, logs);
        }
    }
}

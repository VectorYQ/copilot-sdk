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
 * A resolved MCP registry policy. Send it back unchanged to `mcp.registry.filterConfig`.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryPolicy(
    /** How the policy filters servers. */
    @JsonProperty("filterKind") McpRegistryPolicyFilterKind filterKind,
    /** The policy outcome for telemetry, such as `registry`, `no_org_plan`, or `policy_fetch_error`. */
    @JsonProperty("outcome") String outcome,
    /** Registries that decide which non-default servers are allowed. */
    @JsonProperty("registryUrls") List<String> registryUrls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpRegistryPolicy {}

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
        private McpRegistryPolicyFilterKind filterKind;
        private String outcome;
        private List<String> registryUrls;

        /**
         * Sets the {@code filterKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder filterKind(McpRegistryPolicyFilterKind value) {
            this.filterKind = value;
            return this;
        }

        /**
         * Sets the {@code outcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outcome(String value) {
            this.outcome = value;
            return this;
        }

        /**
         * Sets the {@code registryUrls} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder registryUrls(List<String> value) {
            this.registryUrls = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryPolicy build() {
            if (filterKind == null) throw new IllegalStateException("Missing required property: filterKind");
            if (outcome == null) throw new IllegalStateException("Missing required property: outcome");
            if (registryUrls == null) throw new IllegalStateException("Missing required property: registryUrls");
            return new McpRegistryPolicy(filterKind, outcome, registryUrls);
        }
    }
}

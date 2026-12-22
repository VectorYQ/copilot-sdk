/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * The session's host-provided MCP configuration and its reload revision.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpConfigState.$NullableDeserializer.class)
record McpConfigState(
    /** Opaque reload revision. With `awaitReload`, the revision of the admitted configuration. Without it, a readiness token that also changes while managed MCP policy input is pending. */
    @JsonProperty("reloadRevision") String reloadRevision,
    /** Whether a host-driven MCP load has completed for this session. */
    @JsonProperty("ensured") Boolean ensured,
    /** Whether this session owns its MCP host rather than borrowing a parent host. */
    @JsonProperty("ownsHost") Boolean ownsHost,
    /** The host-provided MCP server map, when one is set. */
    @JsonProperty("mcpServers") Object mcpServers,
    /** Whether the user widened the built-in GitHub MCP tool surface. */
    @JsonProperty("githubMcpUserOverride") Boolean gitHubMcpUserOverride,
    /** The built-in GitHub MCP tool configuration, when one is set. */
    @JsonProperty("githubMcpToolConfig") Object gitHubMcpToolConfig,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpConfigState { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String reloadRevision;
        private Boolean ensured;
        private Boolean ownsHost;
        private Object mcpServers;
        private boolean $presence3;
        private Boolean gitHubMcpUserOverride;
        private Object gitHubMcpToolConfig;
        private boolean $presence5;

        /**
         * Sets the {@code reloadRevision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reloadRevision(String value) {
            this.reloadRevision = value;
            return this;
        }

        /**
         * Sets the {@code ensured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ensured(Boolean value) {
            this.ensured = value;
            return this;
        }

        /**
         * Sets the {@code ownsHost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownsHost(Boolean value) {
            this.ownsHost = value;
            return this;
        }

        /**
         * Sets the {@code mcpServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpServers(Object value) {
            this.mcpServers = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code githubMcpUserOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubMcpUserOverride(Boolean value) {
            this.gitHubMcpUserOverride = value;
            return this;
        }

        /**
         * Sets the {@code githubMcpToolConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubMcpToolConfig(Object value) {
            this.gitHubMcpToolConfig = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigState build() {
            if (reloadRevision == null) throw new IllegalStateException("Missing required property: reloadRevision");
            if (ensured == null) throw new IllegalStateException("Missing required property: ensured");
            if (ownsHost == null) throw new IllegalStateException("Missing required property: ownsHost");
            if (gitHubMcpUserOverride == null) throw new IllegalStateException("Missing required property: githubMcpUserOverride");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && mcpServers == null) $explicitNulls.add("mcpServers");
            if ($presence5 && gitHubMcpToolConfig == null) $explicitNulls.add("githubMcpToolConfig");
            return new McpConfigState(reloadRevision, ensured, ownsHost, mcpServers, gitHubMcpUserOverride, gitHubMcpToolConfig, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("mcpServers") && mcpServers == null) values.put("mcpServers", null);
        if ($explicitNulls.contains("githubMcpToolConfig") && gitHubMcpToolConfig == null) values.put("githubMcpToolConfig", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpConfigState> {
        @Override
        public McpConfigState deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(McpConfigState.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("mcpServers") && tree.get("mcpServers").isNull()) $explicitNulls.add("mcpServers");
            if (tree.has("githubMcpToolConfig") && tree.get("githubMcpToolConfig").isNull()) $explicitNulls.add("githubMcpToolConfig");
            return new McpConfigState(readProperty(context, tree, "reloadRevision", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "ensured", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "ownsHost", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "mcpServers", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "githubMcpUserOverride", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "githubMcpToolConfig", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code mcp.github} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerMcpGithubApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerMcpGithubApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Resolves a secret-free built-in GitHub MCP descriptor through this connection's original credential owner. Preserves invocation tool overrides, shell filters, Azure DevOps narrowing, and cached GitHub IQ selection within the existing two-second inspection budget. Does not start an MCP connection.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpGitHubResolveInvocationResult> resolveForInvocation(McpGithubResolveForInvocationParams params) {
        return caller.invoke("mcp.github.resolveForInvocation", params, McpGitHubResolveInvocationResult.class);
    }

}

/**
 * One invocation's GitHub MCP tool overrides.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpGitHubInvocationToolOptions(
    /** Expose all supported tools. */
    @JsonProperty("enableAllTools") Boolean enableAllTools,
    /** Additional toolsets. */
    @JsonProperty("additionalToolsets") List<String> additionalToolsets,
    /** Additional tools. */
    @JsonProperty("additionalTools") List<String> additionalTools,
    /** Select the insiders endpoint. */
    @JsonProperty("enableInsidersMode") Boolean enableInsidersMode,
    /** Override form deferral when the shared tool resolver supports it. */
    @JsonProperty("disableFormDeferral") Boolean disableFormDeferral
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private Boolean enableAllTools;
        private List<String> additionalToolsets;
        private List<String> additionalTools;
        private Boolean enableInsidersMode;
        private Boolean disableFormDeferral;

        /**
         * Sets the {@code enableAllTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enableAllTools(Boolean value) {
            this.enableAllTools = value;
            return this;
        }

        /**
         * Sets the {@code additionalToolsets} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalToolsets(List<String> value) {
            this.additionalToolsets = value;
            return this;
        }

        /**
         * Sets the {@code additionalTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalTools(List<String> value) {
            this.additionalTools = value;
            return this;
        }

        /**
         * Sets the {@code enableInsidersMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enableInsidersMode(Boolean value) {
            this.enableInsidersMode = value;
            return this;
        }

        /**
         * Sets the {@code disableFormDeferral} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disableFormDeferral(Boolean value) {
            this.disableFormDeferral = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpGitHubInvocationToolOptions build() {
            return new McpGitHubInvocationToolOptions(enableAllTools, additionalToolsets, additionalTools, enableInsidersMode, disableFormDeferral);
        }
    }
}

/**
 * A secret-free GitHub descriptor, an ordinary signed-out result, or a bounded degraded result.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpGitHubResolveInvocationResult.$NullableDeserializer.class)
record McpGitHubResolveInvocationResult(
    /** Built-in descriptor without authentication headers; absent when unavailable. */
    @JsonProperty("server") Object server,
    /** Whether the existing two-second resolution budget expired. */
    @JsonProperty("timedOut") Boolean timedOut,
    /** Resolution failure detail, distinct from an ordinary signed-out result. */
    @JsonProperty("warning") String warning,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpGitHubResolveInvocationResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object server;
        private boolean $presence0;
        private Boolean timedOut;
        private String warning;

        /**
         * Sets the {@code server} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder server(Object value) {
            this.server = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code timedOut} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder timedOut(Boolean value) {
            this.timedOut = value;
            return this;
        }

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder warning(String value) {
            this.warning = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpGitHubResolveInvocationResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && server == null) $explicitNulls.add("server");
            return new McpGitHubResolveInvocationResult(server, WireJson.required(timedOut, "timedOut"), warning, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("server") && server == null) values.put("server", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpGitHubResolveInvocationResult> {
        @Override
        public McpGitHubResolveInvocationResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpGitHubResolveInvocationResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "server");
            return new McpGitHubResolveInvocationResult(WireJson.readProperty(context, tree, "server", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "timedOut", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "warning", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Resolve the authentication-derived built-in without a session or MCP connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpGithubResolveForInvocationParams(
    /** Repository context for host detection and shell availability. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Effective user and trusted repository settings. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("userSettings") Object userSettings,
    /** Invocation tool overrides, above settings. */
    @JsonProperty("flags") McpGitHubInvocationToolOptions flags,
    /** Tool filters used by the session this invocation describes. */
    @JsonProperty("toolFilters") McpShouldExcludeGitHubToolsRequest toolFilters,
    /** Effective disabled servers, after enable overrides. */
    @JsonProperty("disabledServers") List<String> disabledServers,
    /** Client integration identifier for the secret-free descriptor. */
    @JsonProperty("integrationId") String integrationId,
    /** Existing launch populations; account identity comes only from the connection. */
    @JsonProperty("audience") McpInvocationAudience audience
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String workingDirectory;
        private Object userSettings;
        private boolean $presence1;
        private McpGitHubInvocationToolOptions flags;
        private McpShouldExcludeGitHubToolsRequest toolFilters;
        private List<String> disabledServers;
        private String integrationId;
        private McpInvocationAudience audience;

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code userSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userSettings(Object value) {
            this.userSettings = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code flags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flags(McpGitHubInvocationToolOptions value) {
            this.flags = value;
            return this;
        }

        /**
         * Sets the {@code toolFilters} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder toolFilters(McpShouldExcludeGitHubToolsRequest value) {
            this.toolFilters = value;
            return this;
        }

        /**
         * Sets the {@code disabledServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disabledServers(List<String> value) {
            this.disabledServers = value;
            return this;
        }

        /**
         * Sets the {@code integrationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder integrationId(String value) {
            this.integrationId = value;
            return this;
        }

        /**
         * Sets the {@code audience} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder audience(McpInvocationAudience value) {
            this.audience = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpGithubResolveForInvocationParams build() {
            return new McpGithubResolveForInvocationParams(WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(userSettings, "userSettings", $presence1), flags, toolFilters,
                    WireJson.required(disabledServers, "disabledServers"), WireJson.required(integrationId, "integrationId"), WireJson.required(audience, "audience"));
        }
    }
}

/**
 * The session tool filters that decide whether the session still has a shell to run `gh` with.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpShouldExcludeGitHubToolsRequest.$NullableDeserializer.class)
record McpShouldExcludeGitHubToolsRequest(
    /** The session's tool allowlist, when it set one. Omitted means the session constrains nothing this way. */
    @JsonProperty("availableTools") List<String> availableTools,
    /** The session's tool denylist, when it set one. Omitted means the session constrains nothing this way. */
    @JsonProperty("excludedTools") List<String> excludedTools,
    /** How the allowlist and denylist combine when both are set. Omitted uses the default excluded precedence; supply the session's explicit Update selection when present. */
    @JsonProperty("toolFilterPrecedence") OptionsUpdateToolFilterPrecedence toolFilterPrecedence,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpShouldExcludeGitHubToolsRequest { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private List<String> availableTools;
        private List<String> excludedTools;
        private OptionsUpdateToolFilterPrecedence toolFilterPrecedence;
        private boolean $presence2;

        /**
         * Sets the {@code availableTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder availableTools(List<String> value) {
            this.availableTools = value;
            return this;
        }

        /**
         * Sets the {@code excludedTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder excludedTools(List<String> value) {
            this.excludedTools = value;
            return this;
        }

        /**
         * Sets the {@code toolFilterPrecedence} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder toolFilterPrecedence(OptionsUpdateToolFilterPrecedence value) {
            this.toolFilterPrecedence = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpShouldExcludeGitHubToolsRequest build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && toolFilterPrecedence == null) $explicitNulls.add("toolFilterPrecedence");
            return new McpShouldExcludeGitHubToolsRequest(availableTools, excludedTools, toolFilterPrecedence, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("toolFilterPrecedence") && toolFilterPrecedence == null) values.put("toolFilterPrecedence", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpShouldExcludeGitHubToolsRequest> {
        @Override
        public McpShouldExcludeGitHubToolsRequest deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpShouldExcludeGitHubToolsRequest.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "toolFilterPrecedence");
            return new McpShouldExcludeGitHubToolsRequest(WireJson.readProperty(context, tree, "availableTools", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "excludedTools", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "toolFilterPrecedence", new com.fasterxml.jackson.core.type.TypeReference<OptionsUpdateToolFilterPrecedence>() {}), $explicitNulls);
        }
    }
}

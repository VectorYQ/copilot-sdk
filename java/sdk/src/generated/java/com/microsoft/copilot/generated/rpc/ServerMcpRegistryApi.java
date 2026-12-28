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
 * API methods for the {@code mcp.registry} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerMcpRegistryApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerMcpRegistryApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Allocates an ID for one cancellable MCP registry search. The ID exists before the search starts, so callers can cancel before it starts. The networking stack supplies the cancellation namespace. The runtime retains at most 1,024 unused IDs. At capacity, another allocation can reclaim an unused ID. Active searches retain their IDs until they finish.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpRegistryRequestIdResult> allocateRequestId() {
        return caller.invoke("mcp.registry.allocateRequestId", java.util.Map.of(), McpRegistryRequestIdResult.class);
    }

    /**
     * Searches the MCP registry the supplied credential may read, resolving the registry endpoint from policy first. Hosts usually send credential-free `AuthIdentity`; a `token` identity can be resolved only when it embeds a token, while `env` and `gh-cli` identities can use a token embedded in the request first. The runtime follows registry pages, keeps the newest entry per server name, cuts the list to `limit`, and sorts an empty-query result by GitHub stars. Each server object is carried opaquely.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpRegistrySearchResult> search(McpRegistrySearchParams params) {
        return caller.invoke("mcp.registry.search", params, McpRegistrySearchResult.class);
    }

    /**
     * Abandons the registry search that uses the given request ID. It acts only on IDs from `mcp.registry.allocateRequestId`, so it never cancels another component's request. Answers `canceled: true` when it stops a running search. Answers `canceled: false` for unknown or reclaimed IDs, completed or canceled searches, and unused reservations. It releases an unused reservation, so a later search with that ID is refused.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpRegistryCancelResult> cancel(McpRegistryCancelParams params) {
        return caller.invoke("mcp.registry.cancel", params, McpRegistryCancelResult.class);
    }

    /**
     * Resolves the enterprise MCP registry policy for a host that starts MCP servers outside a runtime session. The runtime resolves the account's credential, fetches the policy for the repository at `cwd`, and keeps each credential it resolves redacted from runtime output until the calling connection closes. The credential never crosses the boundary. A policy fetch failure resolves a policy that blocks every non-default server.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpRegistryResolvePolicyResult> resolvePolicy(McpRegistryResolvePolicyParams params) {
        return caller.invoke("mcp.registry.resolvePolicy", params, McpRegistryResolvePolicyResult.class);
    }

    /**
     * Removes the non-default MCP servers that a resolved registry policy blocks from a configuration. A registry policy asks each configured registry about each non-default server. Default servers always pass. The call keeps no state, so a host may filter several configurations with one policy.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpRegistryFilterConfigResult> filterConfig(McpRegistryFilterConfigParams params) {
        return caller.invoke("mcp.registry.filterConfig", params, McpRegistryFilterConfigResult.class);
    }

}

/**
 * Registry search to abandon.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryCancelParams(
    /** Request ID from `mcp.registry.allocateRequestId` that the search uses. */
    @JsonProperty("requestId") Long requestId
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
        private Long requestId;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryCancelParams build() {
            return new McpRegistryCancelParams(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * Whether the cancel reached a live search.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryCancelResult(
    /** True when the cancel stopped a running search. False for unknown or reclaimed IDs, completed or canceled searches, and unused reservations. The cancel releases an unused reservation. */
    @JsonProperty("canceled") Boolean canceled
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
        private Boolean canceled;

        /**
         * Sets the {@code canceled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder canceled(Boolean value) {
            this.canceled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryCancelResult build() {
            return new McpRegistryCancelResult(WireJson.required(canceled, "canceled"));
        }
    }
}

/**
 * An MCP server configuration to filter through a resolved registry policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryFilterConfigParams(
    /** The policy from `mcp.registry.resolvePolicy`. */
    @JsonProperty("policy") McpRegistryPolicy policy,
    /** The configuration to filter, with `mcpServers` keyed by server name. An in-process server carries `serverInstance` as a boolean marker. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Object config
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
        private McpRegistryPolicy policy;
        private Object config;
        private boolean $presence1;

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
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder config(Object value) {
            this.config = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryFilterConfigParams build() {
            return new McpRegistryFilterConfigParams(WireJson.required(policy, "policy"), WireJson.required(config, "config", $presence1));
        }
    }
}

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
            return new McpRegistryFilterConfigResult(WireJson.required(config, "config", $presence0), WireJson.required(filteredServers, "filteredServers"),
                    WireJson.required(allowedServers, "allowedServers"), WireJson.required(logs, "logs"));
        }
    }
}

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
            return new McpRegistryPolicy(WireJson.required(filterKind, "filterKind"), WireJson.required(outcome, "outcome"), WireJson.required(registryUrls, "registryUrls"));
        }
    }
}

/**
 * How a resolved MCP registry policy filters servers.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum McpRegistryPolicyFilterKind {
    /** The {@code noop} variant. */
    NOOP("noop"),
    /** The {@code block_all} variant. */
    BLOCK_ALL("block_all"),
    /** The {@code registry} variant. */
    REGISTRY("registry");

    private final String value;
    McpRegistryPolicyFilterKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpRegistryPolicyFilterKind fromValue(String value) {
        return WireJson.enumValue(values(), McpRegistryPolicyFilterKind::getValue, value, "McpRegistryPolicyFilterKind");
    }
}

/**
 * A log message the host writes to its own log.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryPolicyLog(
    /** Message severity. */
    @JsonProperty("level") McpRegistryPolicyLogLevel level,
    /** Message text. */
    @JsonProperty("message") String message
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
        private McpRegistryPolicyLogLevel level;
        private String message;

        /**
         * Sets the {@code level} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder level(McpRegistryPolicyLogLevel value) {
            this.level = value;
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
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryPolicyLog build() {
            return new McpRegistryPolicyLog(WireJson.required(level, "level"), WireJson.required(message, "message"));
        }
    }
}

/**
 * Severity of an MCP registry policy log message.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum McpRegistryPolicyLogLevel {
    /** The {@code debug} variant. */
    DEBUG("debug"),
    /** The {@code warning} variant. */
    WARNING("warning");

    private final String value;
    McpRegistryPolicyLogLevel(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpRegistryPolicyLogLevel fromValue(String value) {
        return WireJson.enumValue(values(), McpRegistryPolicyLogLevel::getValue, value, "McpRegistryPolicyLogLevel");
    }
}

/**
 * Request id naming a cancellable registry search.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistryRequestIdResult(
    /** Request ID for `mcp.registry.search` and `mcp.registry.cancel`. It serves one search. Allocation can reclaim unused IDs at the 1,024-ID reservation limit. */
    @JsonProperty("requestId") Long requestId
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
        private Long requestId;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryRequestIdResult build() {
            return new McpRegistryRequestIdResult(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * The account and workspace whose MCP registry policy a host applies to servers it starts itself.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpRegistryResolvePolicyParams.$NullableDeserializer.class)
record McpRegistryResolvePolicyParams(
    /** The account whose policy applies, carried opaquely as the host's `AuthInfo`. The runtime resolves its credential and never returns it. Omitted resolves the policy without a credential. */
    @JsonProperty("authInfo") Object authInfo,
    /** A runtime session whose current credential is preferred when it matches `authInfo`. Omitted, unknown, or mismatched sessions resolve the credential from `authInfo` alone. */
    @JsonProperty("sessionId") String sessionId,
    /** The session's third-party MCP policy, as `session.mcp.getThirdPartyPolicy` reports it. */
    @JsonProperty("mcp3pEnabled") Boolean mcp3pEnabled,
    /** Working directory whose repository selects the organization policy. A missing or relative path uses the runtime process directory. */
    @JsonProperty("cwd") String cwd,
    /** User agent for the policy request. Omitted uses the runtime default. */
    @JsonProperty("userAgent") String userAgent,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpRegistryResolvePolicyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object authInfo;
        private boolean $presence0;
        private String sessionId;
        private Boolean mcp3pEnabled;
        private String cwd;
        private String userAgent;

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence0 = true;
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
         * Sets the {@code mcp3pEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcp3pEnabled(Boolean value) {
            this.mcp3pEnabled = value;
            return this;
        }

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userAgent(String value) {
            this.userAgent = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistryResolvePolicyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && authInfo == null) $explicitNulls.add("authInfo");
            return new McpRegistryResolvePolicyParams(authInfo, sessionId, mcp3pEnabled, cwd, userAgent, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpRegistryResolvePolicyParams> {
        @Override
        public McpRegistryResolvePolicyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpRegistryResolvePolicyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo");
            return new McpRegistryResolvePolicyParams(WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "mcp3pEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "userAgent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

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
            return new McpRegistryResolvePolicyResult(WireJson.required(policy, "policy"), WireJson.required(hasGitHubToken, "hasGitHubToken"), registryCount, orgCount,
                    WireJson.required(durationMs, "durationMs"), errorType, statusCode, errorMessage, WireJson.required(logs, "logs"));
        }
    }
}

/**
 * Registry search terms, the credential to search under, and the request id that makes the search cancellable.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistrySearchParams(
    /** Request ID from `mcp.registry.allocateRequestId`. The search refuses unknown, reclaimed, or canceled IDs and IDs that another search or request already uses. */
    @JsonProperty("requestId") Long requestId,
    /** The credential the search runs under, carried opaquely. Hosts usually send credential-free `AuthIdentity`; a `token` identity can be resolved only when it embeds a token, while `env` and `gh-cli` identities can use a token embedded in the request first. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("authInfo") Object authInfo,
    /** Free-text query. Omitted or empty asks the registry for its top servers rather than searching. A value that is not a string is refused. */
    @JsonProperty("query") String query,
    /** Repository used for the policy lookup, as `owner/name`. The policy selects the registry URL and whether the user token goes to the registry. The registry receives this repository only when the policy entry lists it as required context. A value that is not a string is refused. */
    @JsonProperty("repository") String repository,
    /** Maximum number of servers to return. */
    @JsonProperty("limit") Long limit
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
        private Long requestId;
        private Object authInfo;
        private boolean $presence1;
        private String query;
        private String repository;
        private Long limit;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code query} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder query(String value) {
            this.query = value;
            return this;
        }

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repository(String value) {
            this.repository = value;
            return this;
        }

        /**
         * Sets the {@code limit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder limit(Long value) {
            this.limit = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistrySearchParams build() {
            return new McpRegistrySearchParams(WireJson.required(requestId, "requestId"), WireJson.required(authInfo, "authInfo", $presence1), query, repository, WireJson.required(limit, "limit"));
        }
    }
}

/**
 * Servers selected from the registry response.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpRegistrySearchResult(
    /** The server objects, carried opaquely. The runtime follows pages, keeps the newest entry per server name, cuts the list to `limit`, and sorts an empty-query result by GitHub stars. Each server object remains unchanged because the registry owns that shape. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("servers") Object servers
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
        private Object servers;
        private boolean $presence0;

        /**
         * Sets the {@code servers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder servers(Object value) {
            this.servers = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpRegistrySearchResult build() {
            return new McpRegistrySearchResult(WireJson.required(servers, "servers", $presence0));
        }
    }
}

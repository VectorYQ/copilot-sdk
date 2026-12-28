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
 * API methods for the {@code plugins.policy} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerPluginsPolicyApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerPluginsPolicyApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Resolves plugin policy through the original connection's credential owner and retains the effective managed settings layers.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PluginPolicyResolveInvocationResult> resolveForInvocation(PluginsPolicyResolveForInvocationParams params) {
        return caller.invoke("plugins.policy.resolveForInvocation", params, PluginPolicyResolveInvocationResult.class);
    }

}

/**
 * Resolved plugin policy and authoritative failure posture. Fresh successful resolutions retain the original policy layers for mutation guards; cache-only inspection never changes retained policy.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = PluginPolicyResolveInvocationResult.$NullableDeserializer.class)
record PluginPolicyResolveInvocationResult(
    /** Effective device, server, and helper settings when available. */
    @JsonProperty("settings") Object settings,
    /** Raw server policy for hosts that inspect the account layer alone. */
    @JsonProperty("serverResponse") Object serverResponse,
    /** Whether the server policy could not be resolved. */
    @JsonProperty("serverFetchFailed") Boolean serverFetchFailed,
    /** Whether no usable credential was available. */
    @JsonProperty("serverTokenUnavailable") Boolean serverTokenUnavailable,
    /** Whether required fresh confirmation failed and the caller must refuse. */
    @JsonProperty("serverForcedRefreshFailure") Boolean serverForcedRefreshFailure,
    /** Server resolution error, when present. */
    @JsonProperty("serverFetchError") String serverFetchError,
    /** Whether the helper failed. */
    @JsonProperty("policyHelperLoadFailed") Boolean policyHelperLoadFailed,
    /** Whether helper failure requires refusal. */
    @JsonProperty("policyHelperFailClosed") Boolean policyHelperFailClosed,
    /** Whether this host has a configured helper. */
    @JsonProperty("policyHelperConfigured") Boolean policyHelperConfigured,
    /** Resolution diagnostics in source order. */
    @JsonProperty("diagnostics") List<PluginPolicyDiagnostic> diagnostics,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    PluginPolicyResolveInvocationResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object settings;
        private boolean $presence0;
        private Object serverResponse;
        private boolean $presence1;
        private Boolean serverFetchFailed;
        private Boolean serverTokenUnavailable;
        private Boolean serverForcedRefreshFailure;
        private String serverFetchError;
        private Boolean policyHelperLoadFailed;
        private Boolean policyHelperFailClosed;
        private Boolean policyHelperConfigured;
        private List<PluginPolicyDiagnostic> diagnostics;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settings(Object value) {
            this.settings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code serverResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverResponse(Object value) {
            this.serverResponse = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code serverFetchFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverFetchFailed(Boolean value) {
            this.serverFetchFailed = value;
            return this;
        }

        /**
         * Sets the {@code serverTokenUnavailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverTokenUnavailable(Boolean value) {
            this.serverTokenUnavailable = value;
            return this;
        }

        /**
         * Sets the {@code serverForcedRefreshFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverForcedRefreshFailure(Boolean value) {
            this.serverForcedRefreshFailure = value;
            return this;
        }

        /**
         * Sets the {@code serverFetchError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverFetchError(String value) {
            this.serverFetchError = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperLoadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder policyHelperLoadFailed(Boolean value) {
            this.policyHelperLoadFailed = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperFailClosed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder policyHelperFailClosed(Boolean value) {
            this.policyHelperFailClosed = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperConfigured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder policyHelperConfigured(Boolean value) {
            this.policyHelperConfigured = value;
            return this;
        }

        /**
         * Sets the {@code diagnostics} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder diagnostics(List<PluginPolicyDiagnostic> value) {
            this.diagnostics = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginPolicyResolveInvocationResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            if ($presence1 && serverResponse == null) $explicitNulls.add("serverResponse");
            return new PluginPolicyResolveInvocationResult(settings, serverResponse, WireJson.required(serverFetchFailed, "serverFetchFailed"),
                    WireJson.required(serverTokenUnavailable, "serverTokenUnavailable"), WireJson.required(serverForcedRefreshFailure, "serverForcedRefreshFailure"), serverFetchError,
                    WireJson.required(policyHelperLoadFailed, "policyHelperLoadFailed"), WireJson.required(policyHelperFailClosed, "policyHelperFailClosed"),
                    WireJson.required(policyHelperConfigured, "policyHelperConfigured"), WireJson.required(diagnostics, "diagnostics"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        if ($explicitNulls.contains("serverResponse") && serverResponse == null) values.put("serverResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<PluginPolicyResolveInvocationResult> {
        @Override
        public PluginPolicyResolveInvocationResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, PluginPolicyResolveInvocationResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings", "serverResponse");
            return new PluginPolicyResolveInvocationResult(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverFetchFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverTokenUnavailable", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverForcedRefreshFailure", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverFetchError", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "policyHelperLoadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperFailClosed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperConfigured", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "diagnostics", new com.fasterxml.jackson.core.type.TypeReference<List<PluginPolicyDiagnostic>>() {}), $explicitNulls);
        }
    }
}

/**
 * Resolves plugin policy through the requesting connection's original credential owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record PluginsPolicyResolveForInvocationParams(
    /** Working directory used by a directory-sensitive policy helper. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Whether a configured policy helper may run. */
    @JsonProperty("policyHelperEnabled") Boolean policyHelperEnabled,
    /** Reads account and server policy from local caches without network access. */
    @JsonProperty("cacheOnly") Boolean cacheOnly,
    /** Retains authoritative source layers for subsequent guarded mutations. */
    @JsonProperty("retainPolicy") Boolean retainPolicy,
    /** Stops on ingestion exceptions instead of reloading the device layer. */
    @JsonProperty("strict") Boolean strict,
    /** Host client identity supplied to the policy helper. */
    @JsonProperty("clientName") String clientName,
    /** Host user agent supplied to policy retrieval. */
    @JsonProperty("userAgent") String userAgent,
    /** Host platform in Node platform spelling. */
    @JsonProperty("platform") String platform,
    /** Host home directory for policy and cache locations. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** Optional active account identity; credentials still resolve through the original owner. */
    @JsonProperty("authInfo") AuthIdentity authInfo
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
        private Boolean policyHelperEnabled;
        private Boolean cacheOnly;
        private Boolean retainPolicy;
        private Boolean strict;
        private String clientName;
        private String userAgent;
        private String platform;
        private String homeDirectory;
        private AuthIdentity authInfo;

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
         * Sets the {@code policyHelperEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder policyHelperEnabled(Boolean value) {
            this.policyHelperEnabled = value;
            return this;
        }

        /**
         * Sets the {@code cacheOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cacheOnly(Boolean value) {
            this.cacheOnly = value;
            return this;
        }

        /**
         * Sets the {@code retainPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retainPolicy(Boolean value) {
            this.retainPolicy = value;
            return this;
        }

        /**
         * Sets the {@code strict} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder strict(Boolean value) {
            this.strict = value;
            return this;
        }

        /**
         * Sets the {@code clientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientName(String value) {
            this.clientName = value;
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
         * Sets the {@code platform} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder platform(String value) {
            this.platform = value;
            return this;
        }

        /**
         * Sets the {@code homeDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder homeDirectory(String value) {
            this.homeDirectory = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(AuthIdentity value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginsPolicyResolveForInvocationParams build() {
            return new PluginsPolicyResolveForInvocationParams(WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(policyHelperEnabled, "policyHelperEnabled"),
                    WireJson.required(cacheOnly, "cacheOnly"), retainPolicy, WireJson.required(strict, "strict"), WireJson.required(clientName, "clientName"),
                    WireJson.required(userAgent, "userAgent"), WireJson.required(platform, "platform"), WireJson.required(homeDirectory, "homeDirectory"), authInfo);
        }
    }
}

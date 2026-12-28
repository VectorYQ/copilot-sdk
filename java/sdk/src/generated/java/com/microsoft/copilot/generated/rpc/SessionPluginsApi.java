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
 * API methods for the {@code plugins} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionPluginsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code plugins.marketplaces} sub-namespace. */
    public final SessionPluginsMarketplacesApi marketplaces;

    /** @param caller the RPC transport function */
    SessionPluginsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.marketplaces = new SessionPluginsMarketplacesApi(caller, sessionId);
    }

    /**
     * Inspects extension contributions for a changed plugin under the selected session's activation policy and installation root.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionPluginInspectExtensionContributionsResult> inspectExtensionContributions(SessionPluginsInspectExtensionContributionsParams params) {
        return caller.invoke("session.plugins.inspectExtensionContributions", RpcMapper.sessionParams(params, this.sessionId), SessionPluginInspectExtensionContributionsResult.class);
    }

    /**
     * Lists globally installed, live, built-in, and enterprise-managed desired plugins using the live session's authoritative account, working directory, and retained managed policy.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsListResult> list() {
        return caller.invoke("session.plugins.list", java.util.Map.of("sessionId", this.sessionId), SessionPluginsListResult.class);
    }

    /**
     * Installs a plugin using the live session's authoritative account, working directory, and retained managed policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsInstallResult> install(SessionPluginsInstallParams params) {
        return caller.invoke("session.plugins.install", RpcMapper.sessionParams(params, this.sessionId), SessionPluginsInstallResult.class);
    }

    /**
     * Uninstalls a plugin when permitted by the live session's retained managed policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> uninstall(SessionPluginsUninstallParams params) {
        return caller.invoke("session.plugins.uninstall", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Updates an installed plugin using the live session's authoritative account, working directory, and retained managed policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsUpdateResult> update(SessionPluginsUpdateParams params) {
        return caller.invoke("session.plugins.update", RpcMapper.sessionParams(params, this.sessionId), SessionPluginsUpdateResult.class);
    }

    /**
     * Enables installed plugins when permitted by the live session's retained managed policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(SessionPluginsEnableParams params) {
        return caller.invoke("session.plugins.enable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Disables installed plugins when permitted by the live session's retained managed policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(SessionPluginsDisableParams params) {
        return caller.invoke("session.plugins.disable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Reads Team and managed soft plugin defaults for the live session. Does not install plugins or persist user preferences.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsGetDefaultsResult> getDefaults() {
        return caller.invoke("session.plugins.getDefaults", java.util.Map.of("sessionId", this.sessionId), SessionPluginsGetDefaultsResult.class);
    }

    /**
     * Compares an installed plugin version with its cached marketplace catalog. Never fetches or refreshes the checkout.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsCheckUpdateResult> checkUpdate(SessionPluginsCheckUpdateParams params) {
        return caller.invoke("session.plugins.checkUpdate", RpcMapper.sessionParams(params, this.sessionId), SessionPluginsCheckUpdateResult.class);
    }

    /**
     * Reloads the session's plugin set, refreshing MCP servers, custom agents, hooks, and skills cache so SDK-driven changes via `server.plugins.*` take effect immediately.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reload() {
        return reload(null);
    }

    /**
     * Reloads the session's plugin set, refreshing MCP servers, custom agents, hooks, and skills cache so SDK-driven changes via `server.plugins.*` take effect immediately.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reload(SessionPluginsReloadParams params) {
        return caller.invoke("session.plugins.reload", RpcMapper.optionalSessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Reconciles canonical workspace consent and plugin policy for the original embedding host, then returns effective activation.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PluginsResolveActivationResult> resolveActivation() {
        return caller.invoke("session.plugins.resolveActivation", java.util.Map.of("sessionId", this.sessionId), PluginsResolveActivationResult.class);
    }

    /**
     * Installs or updates the plugins the session's managed settings require now, without waiting for the next automatic attempt after a failure, then reloads plugins. Reports progress and failures with the same `session.info` and `session.warning` events as automatic preparation. Fails when the runtime does not prepare managed plugins for the session.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsRetryManagedResult> retryManaged() {
        return retryManaged(null);
    }

    /**
     * Installs or updates the plugins the session's managed settings require now, without waiting for the next automatic attempt after a failure, then reloads plugins. Reports progress and failures with the same `session.info` and `session.warning` events as automatic preparation. Fails when the runtime does not prepare managed plugins for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPluginsRetryManagedResult> retryManaged(SessionPluginsRetryManagedParams params) {
        return caller.invoke("session.plugins.retryManaged", RpcMapper.optionalSessionParams(params, this.sessionId), SessionPluginsRetryManagedResult.class);
    }

    /**
     * Inspects available and inactive plugins with live, external, and trusted bundled provenance under the bound session's configuration and policy.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionPluginInventoryResult> inspectInventory() {
        return caller.invoke("session.plugins.inspectInventory", java.util.Map.of("sessionId", this.sessionId), SessionPluginInventoryResult.class);
    }

}

/**
 * Canonical activation after workspace consent and plugin policy reconciliation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = PluginsResolveActivationResult.$NullableDeserializer.class)
record PluginsResolveActivationResult(
    /** Current working directory of the session. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Authoritative workspace root, when known. */
    @JsonProperty("workspaceRoot") String workspaceRoot,
    /** Whether the runtime trusts the workspace. */
    @JsonProperty("trusted") Boolean trusted,
    /** Current activation, or null before activation resolves. */
    @JsonProperty("snapshot") UIPluginActivationSnapshot snapshot,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    PluginsResolveActivationResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String workingDirectory;
        private String workspaceRoot;
        private boolean $presence1;
        private Boolean trusted;
        private UIPluginActivationSnapshot snapshot;
        private boolean $presence3;

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code workspaceRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workspaceRoot(String value) {
            this.workspaceRoot = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code trusted} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder trusted(Boolean value) {
            this.trusted = value;
            return this;
        }

        /**
         * Sets the {@code snapshot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder snapshot(UIPluginActivationSnapshot value) {
            this.snapshot = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginsResolveActivationResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && workspaceRoot == null) $explicitNulls.add("workspaceRoot");
            if ($presence3 && snapshot == null) $explicitNulls.add("snapshot");
            return new PluginsResolveActivationResult(WireJson.required(workingDirectory, "workingDirectory"), workspaceRoot, WireJson.required(trusted, "trusted"), snapshot, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("workspaceRoot") && workspaceRoot == null) values.put("workspaceRoot", null);
        if ($explicitNulls.contains("snapshot") && snapshot == null) values.put("snapshot", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<PluginsResolveActivationResult> {
        @Override
        public PluginsResolveActivationResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, PluginsResolveActivationResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "workspaceRoot", "snapshot");
            return new PluginsResolveActivationResult(WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "workspaceRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "trusted", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "snapshot", new com.fasterxml.jackson.core.type.TypeReference<UIPluginActivationSnapshot>() {}), $explicitNulls);
        }
    }
}

/**
 * Whether a changed active plugin contributes extension directories, including empty directories.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPluginInspectExtensionContributionsResult(
    /** True when directories exist or the session has no authoritative activation snapshot. */
    @JsonProperty("shipsExtensions") Boolean shipsExtensions,
    /** Canonical extension discovery diagnostics, in resolver order. */
    @JsonProperty("warnings") List<PluginPolicyDiagnostic> warnings
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private Boolean shipsExtensions;
        private List<PluginPolicyDiagnostic> warnings;

        /**
         * Sets the {@code shipsExtensions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder shipsExtensions(Boolean value) {
            this.shipsExtensions = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warnings(List<PluginPolicyDiagnostic> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPluginInspectExtensionContributionsResult build() {
            return new SessionPluginInspectExtensionContributionsResult(WireJson.required(shipsExtensions, "shipsExtensions"), WireJson.required(warnings, "warnings"));
        }
    }
}

/**
 * One available plugin, including inactive live plugins and trusted bundled provenance.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPluginInventoryEntry(
    /** Plugin name from its manifest or installation record. */
    @JsonProperty("name") String name,
    /** Marketplace name, or an empty string for a direct or bundled plugin. */
    @JsonProperty("marketplace") String marketplace,
    /** Current effective enablement, independent of presence on disk. */
    @JsonProperty("enabled") Boolean enabled,
    /** Version reported by the manifest. */
    @JsonProperty("version") String version,
    /** Trusted runtime provenance; bundled plugins use builtin. */
    @JsonProperty("source") String source,
    /** Manifest description, with surrounding whitespace removed for installed and bundled entries. */
    @JsonProperty("description") String description,
    /** Marketplace directory for a live plugin that has no persisted copy. */
    @JsonProperty("installedFrom") String installedFrom,
    /** Resolved content directory; absent for live plugins whose content is unresolved.
This path does not grant filesystem access. */
    @JsonProperty("rootPath") String rootPath,
    /** Identifies an explicit host mount rather than a persisted installation. */
    @JsonProperty("external") Boolean external
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String name;
        private String marketplace;
        private Boolean enabled;
        private String version;
        private String source;
        private String description;
        private String installedFrom;
        private String rootPath;
        private Boolean external;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code marketplace} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder marketplace(String value) {
            this.marketplace = value;
            return this;
        }

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder version(String value) {
            this.version = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code installedFrom} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder installedFrom(String value) {
            this.installedFrom = value;
            return this;
        }

        /**
         * Sets the {@code rootPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder rootPath(String value) {
            this.rootPath = value;
            return this;
        }

        /**
         * Sets the {@code external} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder external(Boolean value) {
            this.external = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPluginInventoryEntry build() {
            return new SessionPluginInventoryEntry(WireJson.required(name, "name"), WireJson.required(marketplace, "marketplace"), WireJson.required(enabled, "enabled"), version, source, description,
                    installedFrom, rootPath, external);
        }
    }
}

/**
 * Available plugin inventory under the selected session's settings, policy, source roots, and trusted bundle registration.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPluginInventoryResult(
    /** Installed, live, and explicit plugins, including disabled entries. */
    @JsonProperty("plugins") List<SessionPluginInventoryEntry> plugins,
    /** Registered bundles before shadowing, for availability and trust checks. */
    @JsonProperty("builtinPlugins") List<SessionPluginInventoryEntry> builtinPlugins
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private List<SessionPluginInventoryEntry> plugins;
        private List<SessionPluginInventoryEntry> builtinPlugins;

        /**
         * Sets the {@code plugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder plugins(List<SessionPluginInventoryEntry> value) {
            this.plugins = value;
            return this;
        }

        /**
         * Sets the {@code builtinPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder builtinPlugins(List<SessionPluginInventoryEntry> value) {
            this.builtinPlugins = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPluginInventoryResult build() {
            return new SessionPluginInventoryResult(WireJson.required(plugins, "plugins"), WireJson.required(builtinPlugins, "builtinPlugins"));
        }
    }
}

/**
 * Inspects extension directories contributed by a changed plugin under the selected session's activation and profile.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPluginsInspectExtensionContributionsParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Plugin name or marketplace-qualified spec whose in-place change can require extension restarts. */
    @JsonProperty("changedPluginSpec") String changedPluginSpec
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String changedPluginSpec;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code changedPluginSpec} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder changedPluginSpec(String value) {
            this.changedPluginSpec = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPluginsInspectExtensionContributionsParams build() {
            return new SessionPluginsInspectExtensionContributionsParams(sessionId, WireJson.required(changedPluginSpec, "changedPluginSpec"));
        }
    }
}

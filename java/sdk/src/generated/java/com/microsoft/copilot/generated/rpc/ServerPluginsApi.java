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
public final class ServerPluginsApi {

    private final RpcCaller caller;

    /** API methods for the {@code plugins.policy} sub-namespace. */
    final ServerPluginsPolicyApi policy;
    /** API methods for the {@code plugins.builtin} sub-namespace. */
    public final ServerPluginsBuiltinApi builtin;
    /** API methods for the {@code plugins.marketplaces} sub-namespace. */
    public final ServerPluginsMarketplacesApi marketplaces;
    /** API methods for the {@code plugins.sources} sub-namespace. */
    final ServerPluginsSourcesApi sources;

    /** @param caller the RPC transport function */
    ServerPluginsApi(RpcCaller caller) {
        this.caller = caller;
        this.policy = new ServerPluginsPolicyApi(caller);
        this.builtin = new ServerPluginsBuiltinApi(caller);
        this.marketplaces = new ServerPluginsMarketplacesApi(caller);
        this.sources = new ServerPluginsSourcesApi(caller);
    }

    /**
     * Lists plugin inventory with invocation settings and policy without changing the existing plugin list operation.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PluginInvocationInventoryResult> inspectInventory(PluginsInspectInventoryParams params) {
        return caller.invoke("plugins.inspectInventory", params, PluginInvocationInventoryResult.class);
    }

    /**
     * Plans installation of an Agent Plugin search candidate from its verified Agent Finder materialisation without writing files. Only candidates that carry a handle can be planned. The review shows only verified data, and installing leaves the plugin disabled until it is enabled through plugins.enable.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginInstallationManagementResult> planInstall(PluginsPlanInstallParams params) {
        return caller.invoke("plugins.planInstall", params, PluginInstallationManagementResult.class);
    }

    /**
     * Consumes one verified Agent Plugin installation plan, requests explicit human consent through installations.confirm on the original connection, then reacquires and verifies every file and registers the plugin, disabled, exactly as a direct plugin install. The installed plugin is listed, enabled and uninstalled through the existing plugins methods.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginInstallationResult> applyInstall(PluginsApplyInstallParams params) {
        return caller.invoke("plugins.applyInstall", params, PluginInstallationResult.class);
    }

    /**
     * Lists plugins installed in user/global state.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsListResult> list() {
        return list(null);
    }

    /**
     * Lists plugins installed in user/global state.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsListResult> list(PluginsListParams params) {
        return caller.invoke("plugins.list", params == null ? java.util.Map.of() : params, PluginsListResult.class);
    }

    /**
     * Installs a plugin from a marketplace, GitHub repo, URL, or local path.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsInstallResult> install(PluginsInstallParams params) {
        return caller.invoke("plugins.install", params, PluginsInstallResult.class);
    }

    /**
     * Uninstalls an installed plugin.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> uninstall(PluginsUninstallParams params) {
        return caller.invoke("plugins.uninstall", params, Void.class);
    }

    /**
     * Updates an installed plugin to its latest published version.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsUpdateResult> update(PluginsUpdateParams params) {
        return caller.invoke("plugins.update", params, PluginsUpdateResult.class);
    }

    /**
     * Updates every installed plugin to its latest published version.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsUpdateAllResult> updateAll() {
        return updateAll(null);
    }

    /**
     * Updates every installed plugin to its latest published version.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsUpdateAllResult> updateAll(PluginsUpdateAllParams params) {
        return caller.invoke("plugins.updateAll", params == null ? java.util.Map.of() : params, PluginsUpdateAllResult.class);
    }

    /**
     * Enables installed plugins for new sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(PluginsEnableParams params) {
        return caller.invoke("plugins.enable", params, Void.class);
    }

    /**
     * Disables installed plugins for new sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(PluginsDisableParams params) {
        return caller.invoke("plugins.disable", params, Void.class);
    }

    /**
     * Runs the sessionStart hooks of one built-in plugin without a session, so that the plugin can do its host setup before the first turn. Settings and managed policy that turn off the plugin or its hooks apply. The hooks run on the host, not in a session sandbox, so managed policy that turns on the sandbox prevents activation. The call fails when managed policy cannot be determined. Extension callers cannot use this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsActivateResult> activate(PluginsActivateParams params) {
        return caller.invoke("plugins.activate", params, PluginsActivateResult.class);
    }

    /**
     * Inspects explicit plugin directories without installation or activation. Configuration editors can preview recognized mounts and manifest diagnostics in caller precedence order.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PluginsScanDirectoriesResult> scanDirectories(PluginsScanDirectoriesParams params) {
        return caller.invoke("plugins.scanDirectories", params, PluginsScanDirectoriesResult.class);
    }

}

/**
 * One plugin in a host invocation's complete merged inventory.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record PluginInvocationInventoryEntry(
    /** Plugin metadata and effective activation. */
    @JsonProperty("plugin") InstalledPluginInfo plugin,
    /** Whether an explicit host directory supplies this plugin. */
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
        private InstalledPluginInfo plugin;
        private Boolean external;

        /**
         * Sets the {@code plugin} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder plugin(InstalledPluginInfo value) {
            this.plugin = value;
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
        public PluginInvocationInventoryEntry build() {
            return new PluginInvocationInventoryEntry(WireJson.required(plugin, "plugin"), WireJson.required(external, "external"));
        }
    }
}

/**
 * Persisted, live, built-in, and host-directory plugins with canonical shadowing and scan diagnostics.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record PluginInvocationInventoryResult(
    /** Merged inventory in canonical precedence order. */
    @JsonProperty("plugins") List<PluginInvocationInventoryEntry> plugins,
    /** Directory scan warnings in source order. */
    @JsonProperty("warnings") List<String> warnings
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
        private List<PluginInvocationInventoryEntry> plugins;
        private List<String> warnings;

        /**
         * Sets the {@code plugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder plugins(List<PluginInvocationInventoryEntry> value) {
            this.plugins = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginInvocationInventoryResult build() {
            return new PluginInvocationInventoryResult(WireJson.required(plugins, "plugins"), WireJson.required(warnings, "warnings"));
        }
    }
}

/**
 * Inspects persisted and live plugins under an explicit effective configuration without changing the existing user-only plugins.list API.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = PluginsInspectInventoryParams.$NullableDeserializer.class)
record PluginsInspectInventoryParams(
    /** Working directory for repository overlay and live marketplace resolution. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Trusted caller-composed read configuration, not persisted by inspection. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("configOverride") Object configOverride,
    /** Seeds pre-migration enablement from installed records below explicit overrides. */
    @JsonProperty("seedEnabledPluginsFromInstalled") Boolean seedEnabledPluginsFromInstalled,
    /** Effective policy for read-only inspection; mutation guards retain their own authority. */
    @JsonProperty("managedSettings") Object managedSettings,
    /** Additional plugin directories in host precedence order. */
    @JsonProperty("pluginDirectories") List<String> pluginDirectories,
    /** Includes pending managed plugins by default. False excludes uninstalled rows before source merging. */
    @JsonProperty("includeUninstalled") Boolean includeUninstalled,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    PluginsInspectInventoryParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String workingDirectory;
        private Object configOverride;
        private boolean $presence1;
        private Boolean seedEnabledPluginsFromInstalled;
        private Object managedSettings;
        private boolean $presence3;
        private List<String> pluginDirectories;
        private Boolean includeUninstalled;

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
         * Sets the {@code configOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configOverride(Object value) {
            this.configOverride = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code seedEnabledPluginsFromInstalled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder seedEnabledPluginsFromInstalled(Boolean value) {
            this.seedEnabledPluginsFromInstalled = value;
            return this;
        }

        /**
         * Sets the {@code managedSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedSettings(Object value) {
            this.managedSettings = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code pluginDirectories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginDirectories(List<String> value) {
            this.pluginDirectories = value;
            return this;
        }

        /**
         * Sets the {@code includeUninstalled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder includeUninstalled(Boolean value) {
            this.includeUninstalled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginsInspectInventoryParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && managedSettings == null) $explicitNulls.add("managedSettings");
            return new PluginsInspectInventoryParams(WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(configOverride, "configOverride", $presence1),
                    WireJson.required(seedEnabledPluginsFromInstalled, "seedEnabledPluginsFromInstalled"), managedSettings, pluginDirectories, includeUninstalled, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("managedSettings") && managedSettings == null) values.put("managedSettings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<PluginsInspectInventoryParams> {
        @Override
        public PluginsInspectInventoryParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, PluginsInspectInventoryParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "managedSettings");
            return new PluginsInspectInventoryParams(WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "configOverride", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "seedEnabledPluginsFromInstalled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "managedSettings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "pluginDirectories", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "includeUninstalled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

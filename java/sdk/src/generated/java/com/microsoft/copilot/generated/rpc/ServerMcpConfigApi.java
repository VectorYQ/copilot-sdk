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
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code mcp.config} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerMcpConfigApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerMcpConfigApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Lists MCP servers from user configuration.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpConfigListResult> list() {
        return list(null);
    }

    /**
     * Lists MCP servers from user configuration.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpConfigListResult> list(McpConfigListParams params) {
        return caller.invoke("mcp.config.list", params == null ? java.util.Map.of() : params, McpConfigListResult.class);
    }

    /**
     * Adds an MCP server to user configuration.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> add(McpConfigAddParams params) {
        return caller.invoke("mcp.config.add", params, Void.class);
    }

    /**
     * Adds an MCP server to user configuration.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> add(McpConfigAddRequest request) {
        return caller.invoke("mcp.config.add", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Reads a persisted MCP document or fresh raw user membership from the selected MCP configuration root. Uses a separate result to preserve existing normalized list response construction in all SDKs.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigReadResult> read() {
        return read(null);
    }

    /**
     * Reads a persisted MCP document or fresh raw user membership from the selected MCP configuration root. Uses a separate result to preserve existing normalized list response construction in all SDKs.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigReadResult> read(McpConfigReadParams params) {
        return caller.invoke("mcp.config.read", params == null ? java.util.Map.of() : params, McpConfigReadResult.class);
    }

    /**
     * Writes a complete persisted MCP configuration document atomically under the existing installation ownership lease and updates its validated cache. Unlike per-server mutations, preserves document-level fields and bulk replacement semantics.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> write(McpConfigWriteParams params) {
        return caller.invoke("mcp.config.write", params, Void.class);
    }

    /**
     * Lists regular JSON files and their modification and birth times in the selected MCP configuration directory, using the existing platform metadata and ordering rules.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigFilesResult> files() {
        return files(null);
    }

    /**
     * Lists regular JSON files and their modification and birth times in the selected MCP configuration directory, using the existing platform metadata and ordering rules.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigFilesResult> files(McpConfigFilesParams params) {
        return caller.invoke("mcp.config.files", params == null ? java.util.Map.of() : params, McpConfigFilesResult.class);
    }

    /**
     * Updates an MCP server in user configuration.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> update(McpConfigUpdateParams params) {
        return caller.invoke("mcp.config.update", params, Void.class);
    }

    /**
     * Removes an MCP server from user configuration.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> remove(McpConfigRemoveParams params) {
        return caller.invoke("mcp.config.remove", params, Void.class);
    }

    /**
     * Removes an MCP server from user configuration.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> remove(McpConfigRemoveRequest request) {
        return caller.invoke("mcp.config.remove", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Enables MCP servers in user configuration for new sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(McpConfigEnableParams params) {
        return caller.invoke("mcp.config.enable", params, Void.class);
    }

    /**
     * Enables MCP servers in user configuration for new sessions.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(McpConfigEnableRequest request) {
        return caller.invoke("mcp.config.enable", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Disables MCP servers in user configuration for new sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(McpConfigDisableParams params) {
        return caller.invoke("mcp.config.disable", params, Void.class);
    }

    /**
     * Disables MCP servers in user configuration for new sessions.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(McpConfigDisableRequest request) {
        return caller.invoke("mcp.config.disable", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Drops this runtime process's in-memory MCP server-definition cache so the next MCP config read observes disk.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reload() {
        return caller.invoke("mcp.config.reload", java.util.Map.of(), Void.class);
    }

    /**
     * Validates and composes additional MCP documents in precedence order without modifying persisted configuration.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigComposeAdditionalResult> composeAdditional(McpConfigComposeAdditionalParams params) {
        return caller.invoke("mcp.config.composeAdditional", params, McpConfigComposeAdditionalResult.class);
    }

    /**
     * Reads fresh persisted user MCP server names under an explicit configuration root, including invalid entries but excluding installation-owned entries. Leaves the validated cache unchanged and requires a trusted host or direct SDK caller.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigUserServerNamesResult> userServerNamesForConfigDir(McpConfigUserServerNamesForConfigDirParams params) {
        return caller.invoke("mcp.config.userServerNamesForConfigDir", params, McpConfigUserServerNamesResult.class);
    }

    /**
     * Composes explicit MCP source inventories through the shared loader, including trusted workspace and on-device sources. This read-only result grants no execution authority.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigMergeSourcesResult> mergeSources(McpConfigMergeSourcesParams params) {
        return caller.invoke("mcp.config.mergeSources", params, McpConfigMergeSourcesResult.class);
    }

}

/**
 * Validates and combines additional MCP documents in source order.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigComposeAdditionalParams(
    /** Documents in low-to-high precedence order. */
    @JsonProperty("sources") List<Object> sources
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
        private List<Object> sources;

        /**
         * Sets the {@code sources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sources(List<Object> value) {
            this.sources = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigComposeAdditionalParams build() {
            return new McpConfigComposeAdditionalParams(WireJson.required(sources, "sources"));
        }
    }
}

/**
 * Validated additional MCP servers in source precedence order. Runtime-owned filtering remains outside the serialized document.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigComposeAdditionalResult(
    /** Server names mapped to their validated document configuration. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("mcpServers") Map<String, Object> mcpServers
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
        private Map<String, Object> mcpServers;

        /**
         * Sets the {@code mcpServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpServers(Map<String, Object> value) {
            this.mcpServers = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigComposeAdditionalResult build() {
            return new McpConfigComposeAdditionalResult(WireJson.required(mcpServers, "mcpServers"));
        }
    }
}

/**
 * One regular JSON file in the MCP configuration directory.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigFile(
    /** File name relative to the MCP configuration directory. */
    @JsonProperty("file") String file,
    /** Modification time in milliseconds since the Unix epoch. */
    @JsonProperty("mtimeMs") Double mtimeMs,
    /** Birth time in milliseconds since the Unix epoch, using the existing platform fallback when unavailable. */
    @JsonProperty("birthtimeMs") Double birthtimeMs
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
        private String file;
        private Double mtimeMs;
        private Double birthtimeMs;

        /**
         * Sets the {@code file} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder file(String value) {
            this.file = value;
            return this;
        }

        /**
         * Sets the {@code mtimeMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mtimeMs(Double value) {
            this.mtimeMs = value;
            return this;
        }

        /**
         * Sets the {@code birthtimeMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder birthtimeMs(Double value) {
            this.birthtimeMs = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigFile build() {
            return new McpConfigFile(WireJson.required(file, "file"), WireJson.required(mtimeMs, "mtimeMs"), WireJson.required(birthtimeMs, "birthtimeMs"));
        }
    }
}

/**
 * MCP configuration directory selection for metadata enumeration.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigFilesParams(
    /** Configuration root override. Omitted uses the host's root without changing its authentication owner. */
    @JsonProperty("configDir") String configDir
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
        private String configDir;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigFilesParams build() {
            return new McpConfigFilesParams(configDir);
        }
    }
}

/**
 * Regular JSON files in the MCP configuration directory, newest modification time first. Unreadable or absent directories return an empty list.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigFilesResult(
    /** File metadata with stable ordering for equal whole-millisecond modification times. */
    @JsonProperty("files") List<McpConfigFile> files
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
        private List<McpConfigFile> files;

        /**
         * Sets the {@code files} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder files(List<McpConfigFile> value) {
            this.files = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigFilesResult build() {
            return new McpConfigFilesResult(WireJson.required(files, "files"));
        }
    }
}

/**
 * Read-only MCP configuration composition from explicit source inventories. The result grants no execution authority.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpConfigMergeSourcesParams.$NullableDeserializer.class)
record McpConfigMergeSourcesParams(
    /** Working directory for workspace discovery and relative source references. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Configuration root for the user MCP document. */
    @JsonProperty("configDir") String configDir,
    /** Repository boundary for upward workspace discovery. */
    @JsonProperty("repoRoot") String repoRoot,
    /** Resolved installed, live, and explicit plugin records in precedence order. */
    @JsonProperty("installedPlugins") List<?> installedPlugins,
    /** Host-bundled plugin records, below user and workspace configuration. */
    @JsonProperty("builtinPlugins") List<?> builtinPlugins,
    /** Additional MCP configuration, merged after the other sources. */
    @JsonProperty("additionalConfig") Object additionalConfig,
    /** Include workspace files only where the runtime confirms folder trust. */
    @JsonProperty("includeWorkspaceSources") Boolean includeWorkspaceSources,
    /** Folder-trust decision already resolved by an admitted in-process CLI host.
Other clients must omit this field and use runtime folder-trust discovery. */
    @JsonProperty("resolvedWorkspaceTrust") Boolean resolvedWorkspaceTrust,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpConfigMergeSourcesParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String configDir;
        private String repoRoot;
        private List<?> installedPlugins;
        private List<?> builtinPlugins;
        private Object additionalConfig;
        private boolean $presence5;
        private Boolean includeWorkspaceSources;
        private Boolean resolvedWorkspaceTrust;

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
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Sets the {@code repoRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoRoot(String value) {
            this.repoRoot = value;
            return this;
        }

        /**
         * Sets the {@code installedPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder installedPlugins(List<?> value) {
            this.installedPlugins = value;
            return this;
        }

        /**
         * Sets the {@code builtinPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder builtinPlugins(List<?> value) {
            this.builtinPlugins = value;
            return this;
        }

        /**
         * Sets the {@code additionalConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalConfig(Object value) {
            this.additionalConfig = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Sets the {@code includeWorkspaceSources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeWorkspaceSources(Boolean value) {
            this.includeWorkspaceSources = value;
            return this;
        }

        /**
         * Sets the {@code resolvedWorkspaceTrust} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resolvedWorkspaceTrust(Boolean value) {
            this.resolvedWorkspaceTrust = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigMergeSourcesParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence5 && additionalConfig == null) $explicitNulls.add("additionalConfig");
            return new McpConfigMergeSourcesParams(WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(configDir, "configDir"), repoRoot, installedPlugins, builtinPlugins,
                    additionalConfig, includeWorkspaceSources, resolvedWorkspaceTrust, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("additionalConfig") && additionalConfig == null) values.put("additionalConfig", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpConfigMergeSourcesParams> {
        @Override
        public McpConfigMergeSourcesParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpConfigMergeSourcesParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "additionalConfig");
            return new McpConfigMergeSourcesParams(WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "configDir", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "repoRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "installedPlugins", new com.fasterxml.jackson.core.type.TypeReference<List<?>>() {}), WireJson.readProperty(context, tree, "builtinPlugins", new com.fasterxml.jackson.core.type.TypeReference<List<?>>() {}), WireJson.readProperty(context, tree, "additionalConfig", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "includeWorkspaceSources", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "resolvedWorkspaceTrust", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Persisted MCP document or fresh raw membership selection. Does not change the existing normalized list response.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigReadParams(
    /** Configuration root override. Omitted uses the host's root without changing its authentication owner. */
    @JsonProperty("configDir") String configDir,
    /** Configuration name beneath mcp-config. Omitted or empty selects mcp-config.json, with the existing extensionless fallback. */
    @JsonProperty("subDir") String subDir,
    /** Result view. Omitted or document returns persisted JSON. Membership returns fresh raw user names without reading or clearing the validated cache. */
    @JsonProperty("view") McpConfigReadView view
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
        private String configDir;
        private String subDir;
        private McpConfigReadView view;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Sets the {@code subDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder subDir(String value) {
            this.subDir = value;
            return this;
        }

        /**
         * Sets the {@code view} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder view(McpConfigReadView value) {
            this.view = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigReadParams build() {
            return new McpConfigReadParams(configDir, subDir, view);
        }
    }
}

/**
 * Persisted MCP document or raw user membership. Separate from the existing normalized list result to preserve public SDK construction patterns.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigReadResult(
    /** Validated persisted JSON, including unknown document fields. Present only for the document view when the file exists. Installation-owned entries are visible only to the admitted host. */
    @JsonProperty("configJson") String configJson,
    /** Fresh raw user server names, including invalid entries and excluding installation-owned entries. Present only for the membership view. */
    @JsonProperty("names") List<String> names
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
        private String configJson;
        private List<String> names;

        /**
         * Sets the {@code configJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configJson(String value) {
            this.configJson = value;
            return this;
        }

        /**
         * Sets the {@code names} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder names(List<String> value) {
            this.names = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigReadResult build() {
            return new McpConfigReadResult(configJson, names);
        }
    }
}

/**
 * Persisted MCP configuration projection. The default document view returns persisted JSON.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum McpConfigReadView {
    /** The {@code document} variant. */
    DOCUMENT("document"),
    /** The {@code membership} variant. */
    MEMBERSHIP("membership");

    private final String value;
    McpConfigReadView(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpConfigReadView fromValue(String value) {
        return WireJson.enumValue(values(), McpConfigReadView::getValue, value, "McpConfigReadView");
    }
}

/**
 * Selects an explicit user MCP configuration root without changing the connection owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigUserServerNamesForConfigDirParams(
    /** Configuration root containing the user MCP document. */
    @JsonProperty("configDir") String configDir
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
        private String configDir;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigUserServerNamesForConfigDirParams build() {
            return new McpConfigUserServerNamesForConfigDirParams(WireJson.required(configDir, "configDir"));
        }
    }
}

/**
 * Fresh user MCP server names, including invalid entries but excluding installation-owned entries. This read does not change the validated configuration cache.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigUserServerNamesResult(
    /** User-owned persisted server names, including entries that validation skips. */
    @JsonProperty("names") List<String> names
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
        private List<String> names;

        /**
         * Sets the {@code names} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder names(List<String> value) {
            this.names = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigUserServerNamesResult build() {
            return new McpConfigUserServerNamesResult(WireJson.required(names, "names"));
        }
    }
}

/**
 * Atomic bulk MCP document write. Uses the same runtime-owned installation leases, validation, metadata preservation, and cache update as persisted configuration writes.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigWriteParams(
    /** Configuration root override. Omitted uses the host's root without changing its authentication owner. */
    @JsonProperty("configDir") String configDir,
    /** Configuration name beneath mcp-config. Omitted or empty selects mcp-config.json, with the existing extensionless fallback. */
    @JsonProperty("subDir") String subDir,
    /** Complete MCP configuration JSON document. Unknown top-level fields remain intact. Invalid server entries use the existing persistence validation rules. */
    @JsonProperty("configJson") String configJson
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
        private String configDir;
        private String subDir;
        private String configJson;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Sets the {@code subDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder subDir(String value) {
            this.subDir = value;
            return this;
        }

        /**
         * Sets the {@code configJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configJson(String value) {
            this.configJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigWriteParams build() {
            return new McpConfigWriteParams(configDir, subDir, WireJson.required(configJson, "configJson"));
        }
    }
}

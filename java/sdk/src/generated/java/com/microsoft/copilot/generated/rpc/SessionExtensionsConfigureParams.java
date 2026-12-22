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
 * Host-owned extension installation inputs. The runtime retains the service, process policy, and connection lifecycle.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionExtensionsConfigureParams.$NullableDeserializer.class)
record SessionExtensionsConfigureParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Existing runtime startup barrier to settle with this installation. */
    @JsonProperty("initialStartupToken") String initialStartupToken,
    /** Configuration home used for extension discovery and logs. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** Project root used for extension discovery. */
    @JsonProperty("projectRoot") String projectRoot,
    /** Session state directory, when workspace storage is enabled. */
    @JsonProperty("sessionStatePath") String sessionStatePath,
    /** Working directory used for extension discovery and child processes. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** SDK module path supplied to extension children. */
    @JsonProperty("sdkPath") String sdkPath,
    /** Environment names excluded from inherited child environments. */
    @JsonProperty("blockedEnv") List<String> blockedEnv,
    /** Source-qualified extension identifiers disabled by the host. */
    @JsonProperty("disabledIds") List<String> disabledIds,
    /** Whether disabled identifiers follow the persisted settings on subsequent reloads. */
    @JsonProperty("disabledIdsFromSettings") Boolean disabledIdsFromSettings,
    /** Discovery sources allowed by workspace trust. Omit to permit every policy-eligible source. */
    @JsonProperty("includeSources") List<String> includeSources,
    /** Whether installation starts extension processes. */
    @JsonProperty("launchProcesses") Boolean launchProcesses,
    /** Whether unchanged activations survive this installation. */
    @JsonProperty("retainProcessesIfUnchanged") Boolean retainProcessesIfUnchanged,
    /** Whether extension management tools can change extension state. */
    @JsonProperty("managementToolsEnabled") Boolean managementToolsEnabled,
    /** Whether this host offers the extension management tools to the model. */
    @JsonProperty("exposeManagementTools") Boolean exposeManagementTools,
    /** Settings file used to persist extension preferences. */
    @JsonProperty("settingsPath") String settingsPath,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionExtensionsConfigureParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private String initialStartupToken;
        private boolean $presence1;
        private String homeDirectory;
        private String projectRoot;
        private String sessionStatePath;
        private boolean $presence4;
        private String workingDirectory;
        private String sdkPath;
        private List<String> blockedEnv;
        private List<String> disabledIds;
        private Boolean disabledIdsFromSettings;
        private List<String> includeSources;
        private boolean $presence10;
        private Boolean launchProcesses;
        private Boolean retainProcessesIfUnchanged;
        private Boolean managementToolsEnabled;
        private Boolean exposeManagementTools;
        private String settingsPath;
        private boolean $presence15;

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
         * Sets the {@code initialStartupToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialStartupToken(String value) {
            this.initialStartupToken = value;
            this.$presence1 = true;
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
         * Sets the {@code projectRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder projectRoot(String value) {
            this.projectRoot = value;
            return this;
        }

        /**
         * Sets the {@code sessionStatePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionStatePath(String value) {
            this.sessionStatePath = value;
            this.$presence4 = true;
            return this;
        }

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
         * Sets the {@code sdkPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sdkPath(String value) {
            this.sdkPath = value;
            return this;
        }

        /**
         * Sets the {@code blockedEnv} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder blockedEnv(List<String> value) {
            this.blockedEnv = value;
            return this;
        }

        /**
         * Sets the {@code disabledIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disabledIds(List<String> value) {
            this.disabledIds = value;
            return this;
        }

        /**
         * Sets the {@code disabledIdsFromSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disabledIdsFromSettings(Boolean value) {
            this.disabledIdsFromSettings = value;
            return this;
        }

        /**
         * Sets the {@code includeSources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder includeSources(List<String> value) {
            this.includeSources = value;
            this.$presence10 = true;
            return this;
        }

        /**
         * Sets the {@code launchProcesses} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder launchProcesses(Boolean value) {
            this.launchProcesses = value;
            return this;
        }

        /**
         * Sets the {@code retainProcessesIfUnchanged} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retainProcessesIfUnchanged(Boolean value) {
            this.retainProcessesIfUnchanged = value;
            return this;
        }

        /**
         * Sets the {@code managementToolsEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managementToolsEnabled(Boolean value) {
            this.managementToolsEnabled = value;
            return this;
        }

        /**
         * Sets the {@code exposeManagementTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder exposeManagementTools(Boolean value) {
            this.exposeManagementTools = value;
            return this;
        }

        /**
         * Sets the {@code settingsPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settingsPath(String value) {
            this.settingsPath = value;
            this.$presence15 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionExtensionsConfigureParams build() {
            if (homeDirectory == null) throw new IllegalStateException("Missing required property: homeDirectory");
            if (projectRoot == null) throw new IllegalStateException("Missing required property: projectRoot");
            if (workingDirectory == null) throw new IllegalStateException("Missing required property: workingDirectory");
            if (sdkPath == null) throw new IllegalStateException("Missing required property: sdkPath");
            if (blockedEnv == null) throw new IllegalStateException("Missing required property: blockedEnv");
            if (disabledIds == null) throw new IllegalStateException("Missing required property: disabledIds");
            if (disabledIdsFromSettings == null) throw new IllegalStateException("Missing required property: disabledIdsFromSettings");
            if (launchProcesses == null) throw new IllegalStateException("Missing required property: launchProcesses");
            if (retainProcessesIfUnchanged == null) throw new IllegalStateException("Missing required property: retainProcessesIfUnchanged");
            if (managementToolsEnabled == null) throw new IllegalStateException("Missing required property: managementToolsEnabled");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && initialStartupToken == null) $explicitNulls.add("initialStartupToken");
            if ($presence4 && sessionStatePath == null) $explicitNulls.add("sessionStatePath");
            if ($presence10 && includeSources == null) $explicitNulls.add("includeSources");
            if ($presence15 && settingsPath == null) $explicitNulls.add("settingsPath");
            return new SessionExtensionsConfigureParams(sessionId, initialStartupToken, homeDirectory, projectRoot, sessionStatePath, workingDirectory, sdkPath, blockedEnv, disabledIds, disabledIdsFromSettings, includeSources, launchProcesses, retainProcessesIfUnchanged, managementToolsEnabled, exposeManagementTools, settingsPath, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("initialStartupToken") && initialStartupToken == null) values.put("initialStartupToken", null);
        if ($explicitNulls.contains("sessionStatePath") && sessionStatePath == null) values.put("sessionStatePath", null);
        if ($explicitNulls.contains("includeSources") && includeSources == null) values.put("includeSources", null);
        if ($explicitNulls.contains("settingsPath") && settingsPath == null) values.put("settingsPath", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionExtensionsConfigureParams> {
        @Override
        public SessionExtensionsConfigureParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(SessionExtensionsConfigureParams.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("initialStartupToken") && tree.get("initialStartupToken").isNull()) $explicitNulls.add("initialStartupToken");
            if (tree.has("sessionStatePath") && tree.get("sessionStatePath").isNull()) $explicitNulls.add("sessionStatePath");
            if (tree.has("includeSources") && tree.get("includeSources").isNull()) $explicitNulls.add("includeSources");
            if (tree.has("settingsPath") && tree.get("settingsPath").isNull()) $explicitNulls.add("settingsPath");
            return new SessionExtensionsConfigureParams(readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "initialStartupToken", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "homeDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "projectRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "sessionStatePath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "sdkPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "blockedEnv", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "disabledIds", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "disabledIdsFromSettings", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "includeSources", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "launchProcesses", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "retainProcessesIfUnchanged", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "managementToolsEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "exposeManagementTools", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "settingsPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

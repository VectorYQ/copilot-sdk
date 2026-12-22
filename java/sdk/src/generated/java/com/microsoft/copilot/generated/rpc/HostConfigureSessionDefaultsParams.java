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

/**
 * Session defaults for an SDK-owned in-process runtime. Omitted values retain runtime defaults.

Authentication remains with the live auth owner or the SDK's authentication configuration.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = HostConfigureSessionDefaultsParams.$NullableDeserializer.class)
record HostConfigureSessionDefaultsParams(
    /** State and configuration directory. Applied before authentication and settings initialization. */
    @JsonProperty("configDirectory") String configDirectory,
    /** Working directory for host defaults and relative launcher paths; does not change process cwd. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Consumer integration identity for sessions created by the host. */
    @JsonProperty("integrationId") String integrationId,
    /** Let the original application configure process telemetry after startup policy resolves.
The runtime queues telemetry until host.configureTelemetry supplies those facts. */
    @JsonProperty("applicationTelemetry") Boolean applicationTelemetry,
    /** Capabilities that the host provides to its sessions. */
    @JsonProperty("sessionCapabilities") List<String> sessionCapabilities,
    /** Use the runtime's CLI capability defaults unless sessionCapabilities is explicit. */
    @JsonProperty("useCliSessionCapabilities") Boolean useCliSessionCapabilities,
    /** Default extension SDK override. An explicit session path takes precedence, even when invalid. */
    @JsonProperty("extensionSdkPath") String extensionSdkPath,
    /** Bundled extension SDK path used when the selected session or host override is absent or invalid. */
    @JsonProperty("bundledExtensionSdkPath") String bundledExtensionSdkPath,
    /** Whether the host supports MCP App requests. */
    @JsonProperty("mcpAppsRequestEnabled") Boolean mcpAppsRequestEnabled,
    /** Whether sessions accept instructions from all configured MCP servers. */
    @JsonProperty("allowAllMcpServerInstructions") Boolean allowAllMcpServerInstructions,
    /** Require managed settings even when a session request does not opt in. */
    @JsonProperty("requireManagedSettings") Boolean requireManagedSettings,
    /** Hook default for SDK creation and cold resume. Raw sessions.open retains its existing defaults. */
    @JsonProperty("sessionLifecycleMode") SessionLifecycleMode sessionLifecycleMode,
    /** Persist local sessions that have no user-supplied name. */
    @JsonProperty("persistUnnamedSessions") Boolean persistUnnamedSessions,
    /** Claim existing local storage before reading a resumed session, including resident resumes. */
    @JsonProperty("claimSessionOnResume") Boolean claimSessionOnResume,
    /** Refuse cold resume when another live process owns the session. Claims before reading history. */
    @JsonProperty("rejectResumeOfSessionInUse") Boolean rejectResumeOfSessionInUse,
    /** Resolved host feature flags. Session construction retains caller-specific flags separately. */
    @JsonProperty("featureFlags") Object featureFlags,
    /** Resolved host experimental feature flags. */
    @JsonProperty("experimentalFeatureFlags") Object experimentalFeatureFlags,
    /** Resolved host non-experimental feature flags. */
    @JsonProperty("nonExperimentalFeatureFlags") Object nonExperimentalFeatureFlags,
    /** Host defaults for the session's live feature service, separate from resolved assignments. */
    @JsonProperty("featureFlagConfiguration") SessionFeatureFlagConfiguration featureFlagConfiguration,
    /** Explicit host preference for context-management tools. */
    @JsonProperty("contextManagementToolsConfigPreference") Boolean contextManagementToolsConfigPreference,
    /** Explicit host preference for subagent context-management tools. */
    @JsonProperty("contextManagementToolsSubagentsConfigPreference") Boolean contextManagementToolsSubagentsConfigPreference,
    /** Audience inputs used by the host's experiment assignment cache. */
    @JsonProperty("expAudience") RuntimeHostExpAudience expAudience,
    /** Explicit host override for the CONNECTORS flag. */
    @JsonProperty("connectorsHostOverride") Boolean connectorsHostOverride,
    /** Explicit host override for the managed MCP experiment. */
    @JsonProperty("managedMcpExpOverride") Object managedMcpExpOverride,
    /** Resolved host value of the MANAGED_MCP_SERVERS flag. */
    @JsonProperty("managedMcpHostOverride") Boolean managedMcpHostOverride,
    /** Host-owned connectors setting, when it replaces the stored user preference. */
    @JsonProperty("connectorsHostConfigPreference") Boolean connectorsHostConfigPreference,
    /** Host flag-resolution environment, separate from the live credential owner. */
    @JsonProperty("connectorFlagEnvironment") Map<String, String> connectorFlagEnvironment,
    /** Default model family for new sessions. */
    @JsonProperty("modelFamily") String modelFamily,
    /** Host-owned built-in plugin descriptors. */
    @JsonProperty("builtinPlugins") List<?> builtinPlugins,
    /** Additional host plugin descriptors. */
    @JsonProperty("additionalPlugins") List<?> additionalPlugins,
    /** Additional MCP server defaults. Explicit session entries take precedence. */
    @JsonProperty("additionalMcpServers") Map<String, Object> additionalMcpServers,
    /** Directory that contains host-provided built-in skills. */
    @JsonProperty("builtinSkillsDirectory") String builtinSkillsDirectory,
    /** Optional destination for session event logs. */
    @JsonProperty("eventsLogDirectory") String eventsLogDirectory,
    /** Include subagent events in the configured event logs. */
    @JsonProperty("eventsLogIncludesSubagents") Boolean eventsLogIncludesSubagents,
    /** When true, start one best-effort background PowerShell prompt resolution as this configuration is applied.
It has no effect off Windows or when a resolution is already reusable or in flight. False or omitted starts nothing. */
    @JsonProperty("powerShellPromptPrewarm") Boolean powerShellPromptPrewarm,
    /** When true, arm the managed MCP policy gate for interactive sessions as this configuration is applied.
Interactive sessions then wait for the managed policy before they start MCP servers. False or omitted changes nothing. */
    @JsonProperty("expectManagedMcpPolicy") Boolean expectManagedMcpPolicy,
    /** Additional secret environment variable names. The runtime strips them from shell, MCP,
extension and hook environments, and redacts their values. Applied before host startup. */
    @JsonProperty("additionalEnvVarNamesToFilterFromShellsAndMcp") List<String> additionalEnvVarNamesToFilterFromShellsAndMcp,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostConfigureSessionDefaultsParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String configDirectory;
        private String workingDirectory;
        private String integrationId;
        private Boolean applicationTelemetry;
        private List<String> sessionCapabilities;
        private Boolean useCliSessionCapabilities;
        private String extensionSdkPath;
        private String bundledExtensionSdkPath;
        private Boolean mcpAppsRequestEnabled;
        private Boolean allowAllMcpServerInstructions;
        private Boolean requireManagedSettings;
        private SessionLifecycleMode sessionLifecycleMode;
        private Boolean persistUnnamedSessions;
        private Boolean claimSessionOnResume;
        private Boolean rejectResumeOfSessionInUse;
        private Object featureFlags;
        private boolean $presence15;
        private Object experimentalFeatureFlags;
        private boolean $presence16;
        private Object nonExperimentalFeatureFlags;
        private boolean $presence17;
        private SessionFeatureFlagConfiguration featureFlagConfiguration;
        private Boolean contextManagementToolsConfigPreference;
        private Boolean contextManagementToolsSubagentsConfigPreference;
        private RuntimeHostExpAudience expAudience;
        private Boolean connectorsHostOverride;
        private Object managedMcpExpOverride;
        private boolean $presence23;
        private Boolean managedMcpHostOverride;
        private Boolean connectorsHostConfigPreference;
        private Map<String, String> connectorFlagEnvironment;
        private String modelFamily;
        private List<?> builtinPlugins;
        private List<?> additionalPlugins;
        private Map<String, Object> additionalMcpServers;
        private String builtinSkillsDirectory;
        private String eventsLogDirectory;
        private Boolean eventsLogIncludesSubagents;
        private Boolean powerShellPromptPrewarm;
        private Boolean expectManagedMcpPolicy;
        private List<String> additionalEnvVarNamesToFilterFromShellsAndMcp;

        /**
         * Sets the {@code configDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configDirectory(String value) {
            this.configDirectory = value;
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
         * Sets the {@code applicationTelemetry} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder applicationTelemetry(Boolean value) {
            this.applicationTelemetry = value;
            return this;
        }

        /**
         * Sets the {@code sessionCapabilities} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionCapabilities(List<String> value) {
            this.sessionCapabilities = value;
            return this;
        }

        /**
         * Sets the {@code useCliSessionCapabilities} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder useCliSessionCapabilities(Boolean value) {
            this.useCliSessionCapabilities = value;
            return this;
        }

        /**
         * Sets the {@code extensionSdkPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder extensionSdkPath(String value) {
            this.extensionSdkPath = value;
            return this;
        }

        /**
         * Sets the {@code bundledExtensionSdkPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder bundledExtensionSdkPath(String value) {
            this.bundledExtensionSdkPath = value;
            return this;
        }

        /**
         * Sets the {@code mcpAppsRequestEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcpAppsRequestEnabled(Boolean value) {
            this.mcpAppsRequestEnabled = value;
            return this;
        }

        /**
         * Sets the {@code allowAllMcpServerInstructions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllMcpServerInstructions(Boolean value) {
            this.allowAllMcpServerInstructions = value;
            return this;
        }

        /**
         * Sets the {@code requireManagedSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requireManagedSettings(Boolean value) {
            this.requireManagedSettings = value;
            return this;
        }

        /**
         * Sets the {@code sessionLifecycleMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionLifecycleMode(SessionLifecycleMode value) {
            this.sessionLifecycleMode = value;
            return this;
        }

        /**
         * Sets the {@code persistUnnamedSessions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder persistUnnamedSessions(Boolean value) {
            this.persistUnnamedSessions = value;
            return this;
        }

        /**
         * Sets the {@code claimSessionOnResume} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder claimSessionOnResume(Boolean value) {
            this.claimSessionOnResume = value;
            return this;
        }

        /**
         * Sets the {@code rejectResumeOfSessionInUse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder rejectResumeOfSessionInUse(Boolean value) {
            this.rejectResumeOfSessionInUse = value;
            return this;
        }

        /**
         * Sets the {@code featureFlags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder featureFlags(Object value) {
            this.featureFlags = value;
            this.$presence15 = true;
            return this;
        }

        /**
         * Sets the {@code experimentalFeatureFlags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder experimentalFeatureFlags(Object value) {
            this.experimentalFeatureFlags = value;
            this.$presence16 = true;
            return this;
        }

        /**
         * Sets the {@code nonExperimentalFeatureFlags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder nonExperimentalFeatureFlags(Object value) {
            this.nonExperimentalFeatureFlags = value;
            this.$presence17 = true;
            return this;
        }

        /**
         * Sets the {@code featureFlagConfiguration} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder featureFlagConfiguration(SessionFeatureFlagConfiguration value) {
            this.featureFlagConfiguration = value;
            return this;
        }

        /**
         * Sets the {@code contextManagementToolsConfigPreference} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder contextManagementToolsConfigPreference(Boolean value) {
            this.contextManagementToolsConfigPreference = value;
            return this;
        }

        /**
         * Sets the {@code contextManagementToolsSubagentsConfigPreference} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder contextManagementToolsSubagentsConfigPreference(Boolean value) {
            this.contextManagementToolsSubagentsConfigPreference = value;
            return this;
        }

        /**
         * Sets the {@code expAudience} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expAudience(RuntimeHostExpAudience value) {
            this.expAudience = value;
            return this;
        }

        /**
         * Sets the {@code connectorsHostOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder connectorsHostOverride(Boolean value) {
            this.connectorsHostOverride = value;
            return this;
        }

        /**
         * Sets the {@code managedMcpExpOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedMcpExpOverride(Object value) {
            this.managedMcpExpOverride = value;
            this.$presence23 = true;
            return this;
        }

        /**
         * Sets the {@code managedMcpHostOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedMcpHostOverride(Boolean value) {
            this.managedMcpHostOverride = value;
            return this;
        }

        /**
         * Sets the {@code connectorsHostConfigPreference} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder connectorsHostConfigPreference(Boolean value) {
            this.connectorsHostConfigPreference = value;
            return this;
        }

        /**
         * Sets the {@code connectorFlagEnvironment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder connectorFlagEnvironment(Map<String, String> value) {
            this.connectorFlagEnvironment = value;
            return this;
        }

        /**
         * Sets the {@code modelFamily} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelFamily(String value) {
            this.modelFamily = value;
            return this;
        }

        /**
         * Sets the {@code builtinPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder builtinPlugins(List<?> value) {
            this.builtinPlugins = value;
            return this;
        }

        /**
         * Sets the {@code additionalPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalPlugins(List<?> value) {
            this.additionalPlugins = value;
            return this;
        }

        /**
         * Sets the {@code additionalMcpServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalMcpServers(Map<String, Object> value) {
            this.additionalMcpServers = value;
            return this;
        }

        /**
         * Sets the {@code builtinSkillsDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder builtinSkillsDirectory(String value) {
            this.builtinSkillsDirectory = value;
            return this;
        }

        /**
         * Sets the {@code eventsLogDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eventsLogDirectory(String value) {
            this.eventsLogDirectory = value;
            return this;
        }

        /**
         * Sets the {@code eventsLogIncludesSubagents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eventsLogIncludesSubagents(Boolean value) {
            this.eventsLogIncludesSubagents = value;
            return this;
        }

        /**
         * Sets the {@code powerShellPromptPrewarm} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder powerShellPromptPrewarm(Boolean value) {
            this.powerShellPromptPrewarm = value;
            return this;
        }

        /**
         * Sets the {@code expectManagedMcpPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expectManagedMcpPolicy(Boolean value) {
            this.expectManagedMcpPolicy = value;
            return this;
        }

        /**
         * Sets the {@code additionalEnvVarNamesToFilterFromShellsAndMcp} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalEnvVarNamesToFilterFromShellsAndMcp(List<String> value) {
            this.additionalEnvVarNamesToFilterFromShellsAndMcp = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostConfigureSessionDefaultsParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence15 && featureFlags == null) $explicitNulls.add("featureFlags");
            if ($presence16 && experimentalFeatureFlags == null) $explicitNulls.add("experimentalFeatureFlags");
            if ($presence17 && nonExperimentalFeatureFlags == null) $explicitNulls.add("nonExperimentalFeatureFlags");
            if ($presence23 && managedMcpExpOverride == null) $explicitNulls.add("managedMcpExpOverride");
            return new HostConfigureSessionDefaultsParams(configDirectory, workingDirectory, integrationId, applicationTelemetry, sessionCapabilities, useCliSessionCapabilities, extensionSdkPath, bundledExtensionSdkPath, mcpAppsRequestEnabled, allowAllMcpServerInstructions, requireManagedSettings, sessionLifecycleMode, persistUnnamedSessions, claimSessionOnResume, rejectResumeOfSessionInUse, featureFlags, experimentalFeatureFlags, nonExperimentalFeatureFlags, featureFlagConfiguration, contextManagementToolsConfigPreference, contextManagementToolsSubagentsConfigPreference, expAudience, connectorsHostOverride, managedMcpExpOverride, managedMcpHostOverride, connectorsHostConfigPreference, connectorFlagEnvironment, modelFamily, builtinPlugins, additionalPlugins, additionalMcpServers, builtinSkillsDirectory, eventsLogDirectory, eventsLogIncludesSubagents, powerShellPromptPrewarm, expectManagedMcpPolicy, additionalEnvVarNamesToFilterFromShellsAndMcp, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("featureFlags") && featureFlags == null) values.put("featureFlags", null);
        if ($explicitNulls.contains("experimentalFeatureFlags") && experimentalFeatureFlags == null) values.put("experimentalFeatureFlags", null);
        if ($explicitNulls.contains("nonExperimentalFeatureFlags") && nonExperimentalFeatureFlags == null) values.put("nonExperimentalFeatureFlags", null);
        if ($explicitNulls.contains("managedMcpExpOverride") && managedMcpExpOverride == null) values.put("managedMcpExpOverride", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<HostConfigureSessionDefaultsParams> {
        @Override
        public HostConfigureSessionDefaultsParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(HostConfigureSessionDefaultsParams.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("featureFlags") && tree.get("featureFlags").isNull()) $explicitNulls.add("featureFlags");
            if (tree.has("experimentalFeatureFlags") && tree.get("experimentalFeatureFlags").isNull()) $explicitNulls.add("experimentalFeatureFlags");
            if (tree.has("nonExperimentalFeatureFlags") && tree.get("nonExperimentalFeatureFlags").isNull()) $explicitNulls.add("nonExperimentalFeatureFlags");
            if (tree.has("managedMcpExpOverride") && tree.get("managedMcpExpOverride").isNull()) $explicitNulls.add("managedMcpExpOverride");
            return new HostConfigureSessionDefaultsParams(readProperty(context, tree, "configDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "integrationId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "applicationTelemetry", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "sessionCapabilities", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "useCliSessionCapabilities", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "extensionSdkPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "bundledExtensionSdkPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "mcpAppsRequestEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "allowAllMcpServerInstructions", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "requireManagedSettings", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "sessionLifecycleMode", new com.fasterxml.jackson.core.type.TypeReference<SessionLifecycleMode>() {}), readProperty(context, tree, "persistUnnamedSessions", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "claimSessionOnResume", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "rejectResumeOfSessionInUse", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "featureFlags", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "experimentalFeatureFlags", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "nonExperimentalFeatureFlags", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "featureFlagConfiguration", new com.fasterxml.jackson.core.type.TypeReference<SessionFeatureFlagConfiguration>() {}), readProperty(context, tree, "contextManagementToolsConfigPreference", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "contextManagementToolsSubagentsConfigPreference", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "expAudience", new com.fasterxml.jackson.core.type.TypeReference<RuntimeHostExpAudience>() {}), readProperty(context, tree, "connectorsHostOverride", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "managedMcpExpOverride", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "managedMcpHostOverride", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "connectorsHostConfigPreference", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "connectorFlagEnvironment", new com.fasterxml.jackson.core.type.TypeReference<Map<String, String>>() {}), readProperty(context, tree, "modelFamily", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "builtinPlugins", new com.fasterxml.jackson.core.type.TypeReference<List<?>>() {}), readProperty(context, tree, "additionalPlugins", new com.fasterxml.jackson.core.type.TypeReference<List<?>>() {}), readProperty(context, tree, "additionalMcpServers", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), readProperty(context, tree, "builtinSkillsDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "eventsLogDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "eventsLogIncludesSubagents", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "powerShellPromptPrewarm", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "expectManagedMcpPolicy", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "additionalEnvVarNamesToFilterFromShellsAndMcp", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

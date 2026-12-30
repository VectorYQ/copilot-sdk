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
import java.util.Map;

/**
 * Evaluation inputs for the bound session's feature service, not authentication claims.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionFeatureFlagsConfigureParams.$NullableDeserializer.class)
public record SessionFeatureFlagsConfigureParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Static staff availability; this does not establish staff authentication. */
    @JsonProperty("isStaff") Boolean isStaff,
    /** GitHub staff population, when the host recorded split populations. */
    @JsonProperty("isStaffGithub") Boolean isStaffGitHub,
    /** Microsoft staff population, when the host recorded split populations. */
    @JsonProperty("isStaffMicrosoft") Boolean isStaffMicrosoft,
    /** Whether experimental features are enabled. */
    @JsonProperty("isExperimental") Boolean isExperimental,
    /** Static team availability; this does not select the authenticated account. */
    @JsonProperty("isTeam") Boolean isTeam,
    /** The retained user-settings snapshot. */
    @JsonProperty("config") Object config,
    /** Explicit static overrides, after environment and user settings. */
    @JsonProperty("flagOverrides") Map<String, Boolean> flagOverrides,
    /** Constructor scalar seed; omission retains the existing constructor snapshot. */
    @JsonProperty("initialSessionFlags") Map<String, Boolean> initialSessionFlags,
    /** Explicit experiment overrides, after delivered assignments. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("expFlagOverrides") Map<String, Object> expFlagOverrides,
    /** Host environment snapshot; omit to use the live process environment. */
    @JsonProperty("environment") Map<String, String> environment,
    /** Install the existing online assignment source unless assignments are explicit. */
    @JsonProperty("online") Boolean online,
    /** Explicit assignment replacement or clear; omission retains current assignments. */
    @JsonProperty("assignments") FeatureFlagAssignmentsUpdate assignments,
    /** Whether online segmentation withholds audience populations. */
    @JsonProperty("streamerMode") Boolean streamerMode,
    /** Installation first-launch time in Unix milliseconds, when known. */
    @JsonProperty("firstLaunchAtMillis") Double firstLaunchAtMillis,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionFeatureFlagsConfigureParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private String sessionId;
        private Boolean isStaff;
        private Boolean isStaffGitHub;
        private Boolean isStaffMicrosoft;
        private Boolean isExperimental;
        private Boolean isTeam;
        private Object config;
        private Map<String, Boolean> flagOverrides;
        private Map<String, Boolean> initialSessionFlags;
        private Map<String, Object> expFlagOverrides;
        private Map<String, String> environment;
        private Boolean online;
        private FeatureFlagAssignmentsUpdate assignments;
        private Boolean streamerMode;
        private Double firstLaunchAtMillis;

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
         * Sets the {@code isStaff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isStaff(Boolean value) {
            this.isStaff = value;
            return this;
        }

        /**
         * Sets the {@code isStaffGithub} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isStaffGitHub(Boolean value) {
            this.isStaffGitHub = value;
            return this;
        }

        /**
         * Sets the {@code isStaffMicrosoft} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isStaffMicrosoft(Boolean value) {
            this.isStaffMicrosoft = value;
            return this;
        }

        /**
         * Sets the {@code isExperimental} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isExperimental(Boolean value) {
            this.isExperimental = value;
            return this;
        }

        /**
         * Sets the {@code isTeam} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isTeam(Boolean value) {
            this.isTeam = value;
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
            this.config = WireJson.trackNull(this.$explicitNulls, "config", value);
            return this;
        }

        /**
         * Sets the {@code flagOverrides} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flagOverrides(Map<String, Boolean> value) {
            this.flagOverrides = value;
            return this;
        }

        /**
         * Sets the {@code initialSessionFlags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialSessionFlags(Map<String, Boolean> value) {
            this.initialSessionFlags = value;
            return this;
        }

        /**
         * Sets the {@code expFlagOverrides} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expFlagOverrides(Map<String, Object> value) {
            this.expFlagOverrides = value;
            return this;
        }

        /**
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder environment(Map<String, String> value) {
            this.environment = value;
            return this;
        }

        /**
         * Sets the {@code online} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder online(Boolean value) {
            this.online = value;
            return this;
        }

        /**
         * Sets the {@code assignments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder assignments(FeatureFlagAssignmentsUpdate value) {
            this.assignments = value;
            return this;
        }

        /**
         * Sets the {@code streamerMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder streamerMode(Boolean value) {
            this.streamerMode = value;
            return this;
        }

        /**
         * Sets the {@code firstLaunchAtMillis} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder firstLaunchAtMillis(Double value) {
            this.firstLaunchAtMillis = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionFeatureFlagsConfigureParams build() {
            return new SessionFeatureFlagsConfigureParams(sessionId, WireJson.required(isStaff, "isStaff"), isStaffGitHub, isStaffMicrosoft, WireJson.required(isExperimental, "isExperimental"),
                    WireJson.required(isTeam, "isTeam"), config, flagOverrides, initialSessionFlags, expFlagOverrides, environment, WireJson.required(online, "online"), assignments,
                    WireJson.required(streamerMode, "streamerMode"), firstLaunchAtMillis, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, config == null ? "config" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionFeatureFlagsConfigureParams> {
        @Override
        public SessionFeatureFlagsConfigureParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionFeatureFlagsConfigureParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "config");
            return new SessionFeatureFlagsConfigureParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "isStaff", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "isStaffGithub", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "isStaffMicrosoft", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "isExperimental", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "isTeam", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "config", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "flagOverrides", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Boolean>>() {}), WireJson.readProperty(context, tree, "initialSessionFlags", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Boolean>>() {}), WireJson.readProperty(context, tree, "expFlagOverrides", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "environment", new com.fasterxml.jackson.core.type.TypeReference<Map<String, String>>() {}), WireJson.readProperty(context, tree, "online", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "assignments", new com.fasterxml.jackson.core.type.TypeReference<FeatureFlagAssignmentsUpdate>() {}), WireJson.readProperty(context, tree, "streamerMode", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "firstLaunchAtMillis", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), $explicitNulls);
        }
    }
}

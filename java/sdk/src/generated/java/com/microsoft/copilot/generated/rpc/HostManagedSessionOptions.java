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

/**
 * Foreground-session inputs for a locally discoverable background host.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostManagedSessionOptions(
    /** Application launch identity used by ownership-checked exit cleanup. */
    @JsonProperty("startedAt") String startedAt,
    /** Initial model selection. */
    @JsonProperty("model") String model,
    /** Initial execution limits. */
    @JsonProperty("limits") SessionLimitsConfig limits,
    /** Custom agent selected before discovery publication. */
    @JsonProperty("agent") String agent,
    /** Initial friendly session name. */
    @JsonProperty("name") String name,
    /** Working directory for the foreground session. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Approve tools and allow unrestricted paths and URLs. */
    @JsonProperty("allowAll") Boolean allowAll,
    /** Approve tool requests without an interactive prompt. */
    @JsonProperty("allowAllTools") Boolean allowAllTools,
    /** Allow unrestricted paths. */
    @JsonProperty("allowAllPaths") Boolean allowAllPaths,
    /** Allow unrestricted URLs. */
    @JsonProperty("allowAllUrls") Boolean allowAllUrls,
    /** Operating-system home directory used for local discovery. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** Optional application state root used for local discovery. */
    @JsonProperty("copilotHome") String copilotHome,
    /** Application version recorded in discovery. */
    @JsonProperty("version") String version
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostManagedSessionOptions {}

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
        private String startedAt;
        private String model;
        private SessionLimitsConfig limits;
        private String agent;
        private String name;
        private String workingDirectory;
        private Boolean allowAll;
        private Boolean allowAllTools;
        private Boolean allowAllPaths;
        private Boolean allowAllUrls;
        private String homeDirectory;
        private String copilotHome;
        private String version;

        /**
         * Sets the {@code startedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder startedAt(String value) {
            this.startedAt = value;
            return this;
        }

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder model(String value) {
            this.model = value;
            return this;
        }

        /**
         * Sets the {@code limits} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder limits(SessionLimitsConfig value) {
            this.limits = value;
            return this;
        }

        /**
         * Sets the {@code agent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agent(String value) {
            this.agent = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder name(String value) {
            this.name = value;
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
         * Sets the {@code allowAll} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAll(Boolean value) {
            this.allowAll = value;
            return this;
        }

        /**
         * Sets the {@code allowAllTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllTools(Boolean value) {
            this.allowAllTools = value;
            return this;
        }

        /**
         * Sets the {@code allowAllPaths} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllPaths(Boolean value) {
            this.allowAllPaths = value;
            return this;
        }

        /**
         * Sets the {@code allowAllUrls} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllUrls(Boolean value) {
            this.allowAllUrls = value;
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
         * Sets the {@code copilotHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder copilotHome(String value) {
            this.copilotHome = value;
            return this;
        }

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder version(String value) {
            this.version = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostManagedSessionOptions build() {
            if (startedAt == null) throw new IllegalStateException("Missing required property: startedAt");
            if (workingDirectory == null) throw new IllegalStateException("Missing required property: workingDirectory");
            if (homeDirectory == null) throw new IllegalStateException("Missing required property: homeDirectory");
            if (version == null) throw new IllegalStateException("Missing required property: version");
            return new HostManagedSessionOptions(startedAt, model, limits, agent, name, workingDirectory, allowAll, allowAllTools, allowAllPaths, allowAllUrls, homeDirectory, copilotHome, version);
        }
    }
}

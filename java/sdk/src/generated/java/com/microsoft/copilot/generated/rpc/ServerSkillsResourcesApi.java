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
 * API methods for the {@code skills.resources} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerSkillsResourcesApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerSkillsResourcesApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Loads standalone skill records and diagnostics with explicit host settings, workspace paths, and plugin sources.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SkillResourceDiscoverResult> discover(SkillsResourcesDiscoverParams params) {
        return caller.invoke("skills.resources.discover", params, SkillResourceDiscoverResult.class);
    }

    /**
     * Registers a skill directory or installs a local or HTTPS definition through the original runtime owner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SkillResourceInstallResult> install(SkillsResourcesInstallParams params) {
        return caller.invoke("skills.resources.install", params, SkillResourceInstallResult.class);
    }

    /**
     * Removes a personal or project skill or unregisters a directory with the existing scoped removal rules.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SkillResourceRemoveResult> remove(SkillsResourcesRemoveParams params) {
        return caller.invoke("skills.resources.remove", params, SkillResourceRemoveResult.class);
    }

    /**
     * Atomically changes one user's skill disable entry under explicit host settings paths.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> setEnabled(SkillsResourcesSetEnabledParams params) {
        return caller.invoke("skills.resources.setEnabled", params, Void.class);
    }

}

/**
 * Host-owned paths and environment for standalone skill management.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SkillResourceContext(
    /** Settings paths and hook environment for the original host. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** Workspace directory for repository sources and relative paths. */
    @JsonProperty("workingDirectory") String workingDirectory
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
        private UserSettingsHostContext context;
        private String workingDirectory;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SkillResourceContext build() {
            return new SkillResourceContext(WireJson.required(context, "context"), WireJson.required(workingDirectory, "workingDirectory"));
        }
    }
}

/**
 * Full local skill inventory and report-and-ignore source diagnostics.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SkillResourceDiscoverResult(
    /** Local skill records with invocation identity, content paths, and command metadata. */
    @JsonProperty("skills") List<Object> skills,
    /** Nonfatal loader and manifest warnings. */
    @JsonProperty("warnings") List<String> warnings,
    /** Explicit plugin scan warnings, separate from skill loader diagnostics. */
    @JsonProperty("sourceWarnings") List<String> sourceWarnings,
    /** Sources that failed to load; the remaining inventory is incomplete. */
    @JsonProperty("errors") List<String> errors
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
        private List<Object> skills;
        private List<String> warnings;
        private List<String> sourceWarnings;
        private List<String> errors;

        /**
         * Sets the {@code skills} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder skills(List<Object> value) {
            this.skills = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Sets the {@code sourceWarnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sourceWarnings(List<String> value) {
            this.sourceWarnings = value;
            return this;
        }

        /**
         * Sets the {@code errors} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder errors(List<String> value) {
            this.errors = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SkillResourceDiscoverResult build() {
            return new SkillResourceDiscoverResult(WireJson.required(skills, "skills"), WireJson.required(warnings, "warnings"), WireJson.required(sourceWarnings, "sourceWarnings"),
                    WireJson.required(errors, "errors"));
        }
    }
}

/**
 * Loads full local skill records, including disabled records and command metadata.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SkillsResourcesDiscoverParams(
    /** Host paths and working directory. */
    @JsonProperty("host") SkillResourceContext host,
    /** Explicit plugin directories, appended after persisted and live plugin sources. */
    @JsonProperty("pluginDirectories") List<String> pluginDirectories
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
        private SkillResourceContext host;
        private List<String> pluginDirectories;

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(SkillResourceContext value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code pluginDirectories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pluginDirectories(List<String> value) {
            this.pluginDirectories = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SkillsResourcesDiscoverParams build() {
            return new SkillsResourcesDiscoverParams(WireJson.required(host, "host"), pluginDirectories);
        }
    }
}

/**
 * Registers a skill directory or installs a local or HTTPS skill definition.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SkillsResourcesInstallParams(
    /** Host paths and working directory. */
    @JsonProperty("host") SkillResourceContext host,
    /** Local file, directory, or HTTPS source. */
    @JsonProperty("source") String source,
    /** Use the preferred project creation directory instead of personal storage. */
    @JsonProperty("project") Boolean project,
    /** User agent for the existing runtime HTTPS fetcher. */
    @JsonProperty("userAgent") String userAgent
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
        private SkillResourceContext host;
        private String source;
        private Boolean project;
        private String userAgent;

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(SkillResourceContext value) {
            this.host = value;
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
         * Sets the {@code project} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder project(Boolean value) {
            this.project = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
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
        public SkillsResourcesInstallParams build() {
            return new SkillsResourcesInstallParams(WireJson.required(host, "host"), WireJson.required(source, "source"), project, userAgent);
        }
    }
}

/**
 * Removes a personal or project skill, or unregisters a custom directory.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SkillsResourcesRemoveParams(
    /** Host paths and working directory. */
    @JsonProperty("host") SkillResourceContext host,
    /** Skill name or registered directory. */
    @JsonProperty("target") String target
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
        private SkillResourceContext host;
        private String target;

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(SkillResourceContext value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code target} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder target(String value) {
            this.target = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SkillsResourcesRemoveParams build() {
            return new SkillsResourcesRemoveParams(WireJson.required(host, "host"), WireJson.required(target, "target"));
        }
    }
}

/**
 * Atomically changes only one user's disabled skill entry under explicit host paths.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SkillsResourcesSetEnabledParams(
    /** Host paths and working directory. */
    @JsonProperty("host") SkillResourceContext host,
    /** Invocation name to enable or disable. */
    @JsonProperty("name") String name,
    /** Desired user-scope enablement. */
    @JsonProperty("enabled") Boolean enabled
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
        private SkillResourceContext host;
        private String name;
        private Boolean enabled;

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(SkillResourceContext value) {
            this.host = value;
            return this;
        }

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SkillsResourcesSetEnabledParams build() {
            return new SkillsResourcesSetEnabledParams(WireJson.required(host, "host"), WireJson.required(name, "name"), WireJson.required(enabled, "enabled"));
        }
    }
}

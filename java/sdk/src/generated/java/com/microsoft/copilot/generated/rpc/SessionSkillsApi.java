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
 * API methods for the {@code skills} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionSkillsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code skills.resources} sub-namespace. */
    final SessionSkillsResourcesApi resources;

    /** @param caller the RPC transport function */
    SessionSkillsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.resources = new SessionSkillsResourcesApi(caller, sessionId);
    }

    /**
     * Lists skills available to the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSkillsListResult> list() {
        return caller.invoke("session.skills.list", java.util.Map.of("sessionId", this.sessionId), SessionSkillsListResult.class);
    }

    /**
     * Returns complete local skill definitions and load diagnostics from the session's canonical inventory. Ensures the inventory is loaded without a separate discovery or managed-policy ingestion. Provider-backed skills are not local definitions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSkillsGetDefinitionsResult> getDefinitions() {
        return caller.invoke("session.skills.getDefinitions", java.util.Map.of("sessionId", this.sessionId), SessionSkillsGetDefinitionsResult.class);
    }

    /**
     * Returns the skills that have been invoked during this session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSkillsGetInvokedResult> getInvoked() {
        return caller.invoke("session.skills.getInvoked", java.util.Map.of("sessionId", this.sessionId), SessionSkillsGetInvokedResult.class);
    }

    /**
     * Enables a skill for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(SessionSkillsEnableParams params) {
        return caller.invoke("session.skills.enable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Disables a skill for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(SessionSkillsDisableParams params) {
        return caller.invoke("session.skills.disable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Reloads skill definitions for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSkillsReloadResult> reload() {
        return caller.invoke("session.skills.reload", java.util.Map.of("sessionId", this.sessionId), SessionSkillsReloadResult.class);
    }

    /**
     * Returns diagnostics from the session's most recent skill load without reloading definitions or waiting for MCP discovery.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSkillsGetDiagnosticsResult> getDiagnostics() {
        return caller.invoke("session.skills.getDiagnostics", java.util.Map.of("sessionId", this.sessionId), SessionSkillsGetDiagnosticsResult.class);
    }

    /**
     * Ensures the session's skill definitions have been loaded from disk.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> ensureLoaded() {
        return caller.invoke("session.skills.ensureLoaded", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Reads already published local and provider skill records without loading skills, reading settings, or publishing events. Returns an empty list before initialization publishes skills and preserves catalog order, visibility, and disabled entries.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionSkillsLoadedSnapshotResult> getLoadedSnapshot() {
        return caller.invoke("session.skills.getLoadedSnapshot", java.util.Map.of("sessionId", this.sessionId), SessionSkillsLoadedSnapshotResult.class);
    }

    /**
     * Inspects full local and provider skill records under the selected session's discovery, activation, and managed policy. Preserves effective disabled identities and loader diagnostics without accepting caller paths or settings.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionSkillsInspectInventoryResult> inspectInventory() {
        return caller.invoke("session.skills.inspectInventory", java.util.Map.of("sessionId", this.sessionId), SessionSkillsInspectInventoryResult.class);
    }

}

/**
 * One published skill, including source labels supplied by a remote host.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionLoadedSkillSnapshotEntry(
    /** Original skill name. */
    @JsonProperty("name") String name,
    /** Human-readable skill purpose. */
    @JsonProperty("description") String description,
    /** Source label as published by the local or remote catalog owner. */
    @JsonProperty("source") String source,
    /** Whether the user can invoke this skill. */
    @JsonProperty("userInvocable") Boolean userInvocable,
    /** Whether model invocation is disabled. */
    @JsonProperty("disableModelInvocation") Boolean disableModelInvocation,
    /** Whether the session enables this skill. */
    @JsonProperty("enabled") Boolean enabled,
    /** Tool names allowed by the skill definition. */
    @JsonProperty("allowedTools") List<String> allowedTools,
    /** Whether this row comes from a plugin command definition. */
    @JsonProperty("isCommand") Boolean isCommand,
    /** Absolute local definition path, when the skill has one. */
    @JsonProperty("filePath") String filePath,
    /** Local resource directory, when the skill has one. */
    @JsonProperty("baseDir") String baseDir,
    /** Loaded definition body, when available. */
    @JsonProperty("content") String content,
    /** Owning plugin's opaque identity. */
    @JsonProperty("pluginId") String pluginId,
    /** Owning plugin's display name. */
    @JsonProperty("pluginName") String pluginName,
    /** Owning plugin's version. */
    @JsonProperty("pluginVersion") String pluginVersion,
    /** Invocation identity supplied by the source. */
    @JsonProperty("invocationName") String invocationName,
    /** Canonical slash-command identity. */
    @JsonProperty("commandName") String commandName,
    /** Freeform argument hint from the definition. */
    @JsonProperty("argumentHint") String argumentHint,
    /** MCP server and resource identity without private activation metadata. */
    @JsonProperty("mcpOrigin") McpSkillOrigin mcpOrigin,
    /** Provider's original name before qualification. */
    @JsonProperty("originalName") String originalName,
    /** Provider-relative definition path. */
    @JsonProperty("relativePath") String relativePath,
    /** Provider-relative resource directory. */
    @JsonProperty("relativeDir") String relativeDir,
    /** Repository boundary for local resource reads. */
    @JsonProperty("repositoryBoundary") String repositoryBoundary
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
        private String name;
        private String description;
        private String source;
        private Boolean userInvocable;
        private Boolean disableModelInvocation;
        private Boolean enabled;
        private List<String> allowedTools;
        private Boolean isCommand;
        private String filePath;
        private String baseDir;
        private String content;
        private String pluginId;
        private String pluginName;
        private String pluginVersion;
        private String invocationName;
        private String commandName;
        private String argumentHint;
        private McpSkillOrigin mcpOrigin;
        private String originalName;
        private String relativePath;
        private String relativeDir;
        private String repositoryBoundary;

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
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code userInvocable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userInvocable(Boolean value) {
            this.userInvocable = value;
            return this;
        }

        /**
         * Sets the {@code disableModelInvocation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disableModelInvocation(Boolean value) {
            this.disableModelInvocation = value;
            return this;
        }

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Sets the {@code allowedTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowedTools(List<String> value) {
            this.allowedTools = value;
            return this;
        }

        /**
         * Sets the {@code isCommand} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isCommand(Boolean value) {
            this.isCommand = value;
            return this;
        }

        /**
         * Sets the {@code filePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder filePath(String value) {
            this.filePath = value;
            return this;
        }

        /**
         * Sets the {@code baseDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder baseDir(String value) {
            this.baseDir = value;
            return this;
        }

        /**
         * Sets the {@code content} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder content(String value) {
            this.content = value;
            return this;
        }

        /**
         * Sets the {@code pluginId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginId(String value) {
            this.pluginId = value;
            return this;
        }

        /**
         * Sets the {@code pluginName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginName(String value) {
            this.pluginName = value;
            return this;
        }

        /**
         * Sets the {@code pluginVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginVersion(String value) {
            this.pluginVersion = value;
            return this;
        }

        /**
         * Sets the {@code invocationName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder invocationName(String value) {
            this.invocationName = value;
            return this;
        }

        /**
         * Sets the {@code commandName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder commandName(String value) {
            this.commandName = value;
            return this;
        }

        /**
         * Sets the {@code argumentHint} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder argumentHint(String value) {
            this.argumentHint = value;
            return this;
        }

        /**
         * Sets the {@code mcpOrigin} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcpOrigin(McpSkillOrigin value) {
            this.mcpOrigin = value;
            return this;
        }

        /**
         * Sets the {@code originalName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder originalName(String value) {
            this.originalName = value;
            return this;
        }

        /**
         * Sets the {@code relativePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder relativePath(String value) {
            this.relativePath = value;
            return this;
        }

        /**
         * Sets the {@code relativeDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder relativeDir(String value) {
            this.relativeDir = value;
            return this;
        }

        /**
         * Sets the {@code repositoryBoundary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repositoryBoundary(String value) {
            this.repositoryBoundary = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionLoadedSkillSnapshotEntry build() {
            return new SessionLoadedSkillSnapshotEntry(WireJson.required(name, "name"), WireJson.required(description, "description"), WireJson.required(source, "source"),
                    WireJson.required(userInvocable, "userInvocable"), WireJson.required(disableModelInvocation, "disableModelInvocation"), WireJson.required(enabled, "enabled"), allowedTools,
                    isCommand, filePath, baseDir, content, pluginId, pluginName, pluginVersion, invocationName, commandName, argumentHint, mcpOrigin, originalName, relativePath, relativeDir,
                    repositoryBoundary);
        }
    }
}

/**
 * A complete skill row for session-owned inspection and catalog publication.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSkillInventoryEntry(
    /** Original skill name. */
    @JsonProperty("name") String name,
    /** Human-readable skill purpose. */
    @JsonProperty("description") String description,
    /** Runtime-owned source classification. */
    @JsonProperty("source") SkillSource source,
    /** Whether the user can invoke this skill. */
    @JsonProperty("userInvocable") Boolean userInvocable,
    /** Whether model invocation is disabled. */
    @JsonProperty("disableModelInvocation") Boolean disableModelInvocation,
    /** Whether the session enables this skill. */
    @JsonProperty("enabled") Boolean enabled,
    /** Tool names allowed by the skill definition. */
    @JsonProperty("allowedTools") List<String> allowedTools,
    /** Whether this row comes from a plugin command definition. */
    @JsonProperty("isCommand") Boolean isCommand,
    /** Absolute local definition path, when the skill has one. */
    @JsonProperty("filePath") String filePath,
    /** Local resource directory, when the skill has one. */
    @JsonProperty("baseDir") String baseDir,
    /** Loaded definition body, when available. */
    @JsonProperty("content") String content,
    /** Owning plugin's opaque identity. */
    @JsonProperty("pluginId") String pluginId,
    /** Owning plugin's display name. */
    @JsonProperty("pluginName") String pluginName,
    /** Owning plugin's version. */
    @JsonProperty("pluginVersion") String pluginVersion,
    /** Invocation identity supplied by the source. */
    @JsonProperty("invocationName") String invocationName,
    /** Canonical slash-command identity. */
    @JsonProperty("commandName") String commandName,
    /** Freeform argument hint from the definition. */
    @JsonProperty("argumentHint") String argumentHint,
    /** MCP server and resource identity without private activation metadata. */
    @JsonProperty("mcpOrigin") McpSkillOrigin mcpOrigin,
    /** Provider's original name before qualification. */
    @JsonProperty("originalName") String originalName,
    /** Provider-relative definition path. */
    @JsonProperty("relativePath") String relativePath,
    /** Provider-relative resource directory. */
    @JsonProperty("relativeDir") String relativeDir,
    /** Repository boundary for local resource reads. */
    @JsonProperty("repositoryBoundary") String repositoryBoundary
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
        private String name;
        private String description;
        private SkillSource source;
        private Boolean userInvocable;
        private Boolean disableModelInvocation;
        private Boolean enabled;
        private List<String> allowedTools;
        private Boolean isCommand;
        private String filePath;
        private String baseDir;
        private String content;
        private String pluginId;
        private String pluginName;
        private String pluginVersion;
        private String invocationName;
        private String commandName;
        private String argumentHint;
        private McpSkillOrigin mcpOrigin;
        private String originalName;
        private String relativePath;
        private String relativeDir;
        private String repositoryBoundary;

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
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder source(SkillSource value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code userInvocable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userInvocable(Boolean value) {
            this.userInvocable = value;
            return this;
        }

        /**
         * Sets the {@code disableModelInvocation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disableModelInvocation(Boolean value) {
            this.disableModelInvocation = value;
            return this;
        }

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Sets the {@code allowedTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowedTools(List<String> value) {
            this.allowedTools = value;
            return this;
        }

        /**
         * Sets the {@code isCommand} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isCommand(Boolean value) {
            this.isCommand = value;
            return this;
        }

        /**
         * Sets the {@code filePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder filePath(String value) {
            this.filePath = value;
            return this;
        }

        /**
         * Sets the {@code baseDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder baseDir(String value) {
            this.baseDir = value;
            return this;
        }

        /**
         * Sets the {@code content} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder content(String value) {
            this.content = value;
            return this;
        }

        /**
         * Sets the {@code pluginId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginId(String value) {
            this.pluginId = value;
            return this;
        }

        /**
         * Sets the {@code pluginName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginName(String value) {
            this.pluginName = value;
            return this;
        }

        /**
         * Sets the {@code pluginVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginVersion(String value) {
            this.pluginVersion = value;
            return this;
        }

        /**
         * Sets the {@code invocationName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder invocationName(String value) {
            this.invocationName = value;
            return this;
        }

        /**
         * Sets the {@code commandName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder commandName(String value) {
            this.commandName = value;
            return this;
        }

        /**
         * Sets the {@code argumentHint} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder argumentHint(String value) {
            this.argumentHint = value;
            return this;
        }

        /**
         * Sets the {@code mcpOrigin} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcpOrigin(McpSkillOrigin value) {
            this.mcpOrigin = value;
            return this;
        }

        /**
         * Sets the {@code originalName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder originalName(String value) {
            this.originalName = value;
            return this;
        }

        /**
         * Sets the {@code relativePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder relativePath(String value) {
            this.relativePath = value;
            return this;
        }

        /**
         * Sets the {@code relativeDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder relativeDir(String value) {
            this.relativeDir = value;
            return this;
        }

        /**
         * Sets the {@code repositoryBoundary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repositoryBoundary(String value) {
            this.repositoryBoundary = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSkillInventoryEntry build() {
            return new SessionSkillInventoryEntry(WireJson.required(name, "name"), WireJson.required(description, "description"), WireJson.required(source, "source"),
                    WireJson.required(userInvocable, "userInvocable"), WireJson.required(disableModelInvocation, "disableModelInvocation"), WireJson.required(enabled, "enabled"), allowedTools,
                    isCommand, filePath, baseDir, content, pluginId, pluginName, pluginVersion, invocationName, commandName, argumentHint, mcpOrigin, originalName, relativePath, relativeDir,
                    repositoryBoundary);
        }
    }
}

/**
 * Full inventory under the selected session's discovery and activation policy.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSkillsInspectInventoryResult(
    /** Full local and provider rows visible to this session. */
    @JsonProperty("skills") List<SessionSkillInventoryEntry> skills,
    /** Effective disabled identities, including host and MCP aliases. */
    @JsonProperty("disabledSkills") List<String> disabledSkills,
    /** Nonfatal loader warnings. */
    @JsonProperty("warnings") List<String> warnings,
    /** Source failures that make this inventory incomplete. */
    @JsonProperty("errors") List<String> errors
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
        private List<SessionSkillInventoryEntry> skills;
        private List<String> disabledSkills;
        private List<String> warnings;
        private List<String> errors;

        /**
         * Sets the {@code skills} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skills(List<SessionSkillInventoryEntry> value) {
            this.skills = value;
            return this;
        }

        /**
         * Sets the {@code disabledSkills} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disabledSkills(List<String> value) {
            this.disabledSkills = value;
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
         * Sets the {@code errors} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        public SessionSkillsInspectInventoryResult build() {
            return new SessionSkillsInspectInventoryResult(WireJson.required(skills, "skills"), WireJson.required(disabledSkills, "disabledSkills"), WireJson.required(warnings, "warnings"),
                    WireJson.required(errors, "errors"));
        }
    }
}

/**
 * Already published skill records without discovery or catalog refresh.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSkillsLoadedSnapshotResult(
    /** Visible local and provider records in their current catalog order, including disabled skills. */
    @JsonProperty("skills") List<SessionLoadedSkillSnapshotEntry> skills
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
        private List<SessionLoadedSkillSnapshotEntry> skills;

        /**
         * Sets the {@code skills} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skills(List<SessionLoadedSkillSnapshotEntry> value) {
            this.skills = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSkillsLoadedSnapshotResult build() {
            return new SessionSkillsLoadedSnapshotResult(WireJson.required(skills, "skills"));
        }
    }
}

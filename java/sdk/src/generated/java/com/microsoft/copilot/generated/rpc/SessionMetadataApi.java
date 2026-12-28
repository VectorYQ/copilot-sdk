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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code metadata} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionMetadataApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionMetadataApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reads repository context only when the session host permits local Git operations.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataGetWorkingDirectoryContextResult> getWorkingDirectoryContext(SessionMetadataGetWorkingDirectoryContextParams params) {
        return caller.invoke("session.metadata.getWorkingDirectoryContext", RpcMapper.sessionParams(params, this.sessionId), SessionMetadataGetWorkingDirectoryContextResult.class);
    }

    /**
     * Returns a snapshot of the session's identifying metadata, mode, agent, and remote info.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataSnapshotResult> snapshot() {
        return caller.invoke("session.metadata.snapshot", java.util.Map.of("sessionId", this.sessionId), SessionMetadataSnapshotResult.class);
    }

    /**
     * Returns the client-owned string metadata persisted with this local session. The metadata is not included in model context, events, telemetry, snapshots, or remote exports.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ClientMetadata> getClientMetadata() {
        return caller.invoke("session.metadata.getClientMetadata", java.util.Map.of("sessionId", this.sessionId), ClientMetadata.class);
    }

    /**
     * Atomically patches the client-owned string metadata persisted with this local session and returns the committed bag.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ClientMetadata> updateClientMetadata(SessionMetadataUpdateClientMetadataParams params) {
        return caller.invoke("session.metadata.updateClientMetadata", RpcMapper.sessionParams(params, this.sessionId), ClientMetadata.class);
    }

    /**
     * Reports whether the local session is currently processing user/agent messages.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataIsProcessingResult> isProcessing() {
        return caller.invoke("session.metadata.isProcessing", java.util.Map.of("sessionId", this.sessionId), SessionMetadataIsProcessingResult.class);
    }

    /**
     * Reads identifying metadata from the live session without workspace I/O, execution-directory restoration, or event publication.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<MetadataGetLiveMetadataResult> getLiveMetadata() {
        return caller.invoke("session.metadata.getLiveMetadata", java.util.Map.of("sessionId", this.sessionId), MetadataGetLiveMetadataResult.class);
    }

    /**
     * Returns a snapshot of activity flags for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataActivityResult> activity() {
        return caller.invoke("session.metadata.activity", java.util.Map.of("sessionId", this.sessionId), SessionMetadataActivityResult.class);
    }

    /**
     * Returns the token breakdown for the session's current context window for a given model.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataContextInfoResult> contextInfo(SessionMetadataContextInfoParams params) {
        return caller.invoke("session.metadata.contextInfo", RpcMapper.sessionParams(params, this.sessionId), SessionMetadataContextInfoResult.class);
    }

    /**
     * Returns the experimental per-source attribution breakdown of the session's current context window as a flat list of entries (skills, subagents, MCP servers, built-in tools, plugin rollups, system/tool-definition costs, with nesting via parentId), plus the successful compaction count. The heaviest individual messages are available separately via `metadata.getContextHeaviestMessages`. Returns null until the session has initialized its system prompt and tool metadata.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataGetContextAttributionResult> getContextAttribution() {
        return caller.invoke("session.metadata.getContextAttribution", java.util.Map.of("sessionId", this.sessionId), SessionMetadataGetContextAttributionResult.class);
    }

    /**
     * Returns the largest individual messages currently in the session's context window, most-expensive first. Companion to `metadata.getContextAttribution`. Returns an empty list until the session has initialized.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataGetContextHeaviestMessagesResult> getContextHeaviestMessages(SessionMetadataGetContextHeaviestMessagesParams params) {
        return caller.invoke("session.metadata.getContextHeaviestMessages", RpcMapper.sessionParams(params, this.sessionId), SessionMetadataGetContextHeaviestMessagesResult.class);
    }

    /**
     * Records a working-directory/git context change and emits a `session.context_changed` event. For a local session, a report whose `cwd` diverges from the session's current working directory is ignored (the call still succeeds but records nothing and emits no event): a local session's working directory is authoritative and is moved via `metadata.setWorkingDirectory` (or an SDK `session.resume` that supplies a `workingDirectory`), not by this method.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> recordContextChange(SessionMetadataRecordContextChangeParams params) {
        return caller.invoke("session.metadata.recordContextChange", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Updates the session's working directory. For local sessions the target is validated first (an absolute path that exists on disk) and the permission primary directory is re-based; a rejected validation fails the call before any session state changes.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataSetWorkingDirectoryResult> setWorkingDirectory(SessionMetadataSetWorkingDirectoryParams params) {
        return caller.invoke("session.metadata.setWorkingDirectory", RpcMapper.sessionParams(params, this.sessionId), SessionMetadataSetWorkingDirectoryResult.class);
    }

    /**
     * Re-tokenizes the session's existing messages against a model and returns aggregate token totals.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMetadataRecomputeContextTokensResult> recomputeContextTokens(SessionMetadataRecomputeContextTokensParams params) {
        return caller.invoke("session.metadata.recomputeContextTokens", RpcMapper.sessionParams(params, this.sessionId), SessionMetadataRecomputeContextTokensResult.class);
    }

}

/**
 * Identifying metadata held by the live session, read without workspace I/O or execution-directory restoration.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = MetadataGetLiveMetadataResult.$NullableDeserializer.class)
record MetadataGetLiveMetadataResult(
    /** ISO 8601 time when the session started. */
    @JsonProperty("startTime") String startTime,
    /** Current session summary, when one is set. */
    @JsonProperty("summary") String summary,
    /** SDK client name that identifies the session's consumer, when one is set. */
    @JsonProperty("clientName") String clientName,
    /** Repository name in the session's current options, when one is set. */
    @JsonProperty("repositoryName") String repositoryName,
    /** ID of the parent session that spawned this detached session, when the session is detached. */
    @JsonProperty("detachedFromSpawningParentSessionId") String detachedFromSpawningParentSessionId,
    /** Whether the host granted authoritative trust to the session's workspace. False when trust comes only from persisted folder-trust state. */
    @JsonProperty("authoritativeWorkspaceTrust") Boolean authoritativeWorkspaceTrust,
    /** Whether runtime discovery of supported configuration is enabled for the session. */
    @JsonProperty("enableConfigDiscovery") Boolean enableConfigDiscovery,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    MetadataGetLiveMetadataResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String startTime;
        private String summary;
        private boolean $presence1;
        private String clientName;
        private boolean $presence2;
        private String repositoryName;
        private boolean $presence3;
        private String detachedFromSpawningParentSessionId;
        private boolean $presence4;
        private Boolean authoritativeWorkspaceTrust;
        private Boolean enableConfigDiscovery;

        /**
         * Sets the {@code startTime} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder startTime(String value) {
            this.startTime = value;
            return this;
        }

        /**
         * Sets the {@code summary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder summary(String value) {
            this.summary = value;
            this.$presence1 = true;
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
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code repositoryName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repositoryName(String value) {
            this.repositoryName = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code detachedFromSpawningParentSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder detachedFromSpawningParentSessionId(String value) {
            this.detachedFromSpawningParentSessionId = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code authoritativeWorkspaceTrust} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authoritativeWorkspaceTrust(Boolean value) {
            this.authoritativeWorkspaceTrust = value;
            return this;
        }

        /**
         * Sets the {@code enableConfigDiscovery} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enableConfigDiscovery(Boolean value) {
            this.enableConfigDiscovery = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public MetadataGetLiveMetadataResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && summary == null) $explicitNulls.add("summary");
            if ($presence2 && clientName == null) $explicitNulls.add("clientName");
            if ($presence3 && repositoryName == null) $explicitNulls.add("repositoryName");
            if ($presence4 && detachedFromSpawningParentSessionId == null) $explicitNulls.add("detachedFromSpawningParentSessionId");
            return new MetadataGetLiveMetadataResult(WireJson.required(startTime, "startTime"), summary, clientName, repositoryName, detachedFromSpawningParentSessionId, authoritativeWorkspaceTrust,
                    enableConfigDiscovery, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("summary") && summary == null) values.put("summary", null);
        if ($explicitNulls.contains("clientName") && clientName == null) values.put("clientName", null);
        if ($explicitNulls.contains("repositoryName") && repositoryName == null) values.put("repositoryName", null);
        if ($explicitNulls.contains("detachedFromSpawningParentSessionId") && detachedFromSpawningParentSessionId == null) values.put("detachedFromSpawningParentSessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<MetadataGetLiveMetadataResult> {
        @Override
        public MetadataGetLiveMetadataResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, MetadataGetLiveMetadataResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "summary", "clientName", "repositoryName", "detachedFromSpawningParentSessionId");
            return new MetadataGetLiveMetadataResult(WireJson.readProperty(context, tree, "startTime", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "summary", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "repositoryName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "detachedFromSpawningParentSessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "authoritativeWorkspaceTrust", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "enableConfigDiscovery", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

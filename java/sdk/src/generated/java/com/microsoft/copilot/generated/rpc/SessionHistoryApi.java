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
 * API methods for the {@code history} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionHistoryApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionHistoryApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Appends imported user messages, assistant messages, tool invocations, and tool results without running a model or executing tools. Validates the batch before appending, generates native event IDs and timestamps, and flushes the configured event writer before returning. Call before sending new prompts.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> importConversation(SessionHistoryImportConversationParams params) {
        return caller.invoke("session.history.importConversation", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Compacts the session history to reduce context usage.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryCompactResult> compact() {
        return compact(null);
    }

    /**
     * Compacts the session history to reduce context usage.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryCompactResult> compact(SessionHistoryCompactParams params) {
        return caller.invoke("session.history.compact", RpcMapper.optionalSessionParams(params, this.sessionId), SessionHistoryCompactResult.class);
    }

    /**
     * Truncates persisted session history to a specific event.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryTruncateResult> truncate(SessionHistoryTruncateParams params) {
        return caller.invoke("session.history.truncate", RpcMapper.sessionParams(params, this.sessionId), SessionHistoryTruncateResult.class);
    }

    /**
     * Lists the user turns that the session can rewind to. Never rejects for a busy session: rewind reads need the session's file-change captures to be settled, so a session that still holds active work answers with `unavailableReason: "session-busy"` and no points, which the caller can retry.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryListRewindPointsResult> listRewindPoints() {
        return caller.invoke("session.history.listRewindPoints", java.util.Map.of("sessionId", this.sessionId), SessionHistoryListRewindPointsResult.class);
    }

    /**
     * Reports whether the local session's state directory holds durable evidence that file-change tracking was active in an earlier run. A passive disk read: it does not enable tracking or wait for the session to become idle. Reports false for a session without a local state directory.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HistoryWasFileChangeTrackingActiveResult> wasFileChangeTrackingActive() {
        return caller.invoke("session.history.wasFileChangeTrackingActive", java.util.Map.of("sessionId", this.sessionId), HistoryWasFileChangeTrackingActiveResult.class);
    }

    /**
     * Enables rewind file-change tracking for a session with a local state directory. The rewind store loads earlier snapshots from that directory. Idempotent: a session that already tracks file changes is left unchanged. Fails for a session without a local state directory.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> enableFileChangeTracking() {
        return caller.invoke("session.history.enableFileChangeTracking", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Stops rewind file-change tracking for the session's current registration. The rewind store finalizes the active turn and flushes it to disk. A later enable for the same registration does nothing. A no-op when the session does not track file changes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> disableFileChangeTracking() {
        return caller.invoke("session.history.disableFileChangeTracking", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Returns the session's chat history in conversation order. Deferred shell output is first written to the given directory or restored inline, and the hydrated history is kept on the session. Runtime-private message fields are removed.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HistoryGetChatMessagesResult> getChatMessages(SessionHistoryGetChatMessagesParams params) {
        return caller.invoke("session.history.getChatMessages", RpcMapper.sessionParams(params, this.sessionId), HistoryGetChatMessagesResult.class);
    }

    /**
     * Previews the files that a conversation-and-files rewind would restore.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryPreviewRewindResult> previewRewind(SessionHistoryPreviewRewindParams params) {
        return caller.invoke("session.history.previewRewind", RpcMapper.sessionParams(params, this.sessionId), SessionHistoryPreviewRewindResult.class);
    }

    /**
     * Rewinds the session conversation, optionally restoring files changed by the discarded turns. Not crash-atomic: file restore and conversation truncation are separate stores, applied in that order, so a process crash between them can leave the workspace rewound while the conversation still contains the discarded turns. There is no recovery journal; re-running the same rewind is the recovery path for a crash before truncation lands, since file restore is idempotent (already-restored files are reported as skipped) and truncation is re-derived from the still-retained boundary event. After truncation lands that boundary no longer exists, so the same request is rejected; the only stage that can still be outstanding is snapshot pruning, whose failure leaves orphan snapshots the capture store tolerates. The reverse inconsistency cannot occur, because truncation is never applied before file restore succeeds.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryRewindResult> rewind(SessionHistoryRewindParams params) {
        return caller.invoke("session.history.rewind", RpcMapper.sessionParams(params, this.sessionId), SessionHistoryRewindResult.class);
    }

    /**
     * Cancels any in-progress background compaction on a local session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryCancelBackgroundCompactionResult> cancelBackgroundCompaction() {
        return caller.invoke("session.history.cancelBackgroundCompaction", java.util.Map.of("sessionId", this.sessionId), SessionHistoryCancelBackgroundCompactionResult.class);
    }

    /**
     * Replaces this local session's compaction settings: the model, prompt and reasoning effort its automatic and manual compactions use. Each call replaces all three: an omitted field returns to its default. Settings are held in memory only, so re-apply them after resuming the session in a new process. A change applies to compactions that start afterwards, except that automatic compactions keep the model the running turn already chose for them until that turn ends; a compaction already in progress may still pick up a new reasoning effort. Rejects on a remote session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> setCompactionConfig(SessionHistorySetCompactionConfigParams params) {
        return caller.invoke("session.history.setCompactionConfig", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Aborts any in-progress manual compaction on a local session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryAbortManualCompactionResult> abortManualCompaction() {
        return caller.invoke("session.history.abortManualCompaction", java.util.Map.of("sessionId", this.sessionId), SessionHistoryAbortManualCompactionResult.class);
    }

    /**
     * Produces a markdown summary of the session's conversation context for hand-off scenarios.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistorySummarizeForHandoffResult> summarizeForHandoff() {
        return caller.invoke("session.history.summarizeForHandoff", java.util.Map.of("sessionId", this.sessionId), SessionHistorySummarizeForHandoffResult.class);
    }

    /**
     * Clears the session's conversation history, keeping only system and developer messages, and seeds the fresh context window with a first user message. Must be called from inside a tool handler: the clear has to drop the results of the tool calls its wipe orphans, and it rejects when no tool call is in flight.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionHistoryClearContextResult> clearContext(SessionHistoryClearContextParams params) {
        return caller.invoke("session.history.clearContext", RpcMapper.sessionParams(params, this.sessionId), SessionHistoryClearContextResult.class);
    }

}

/**
 * The session's chat history with deferred shell output hydrated.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HistoryGetChatMessagesResult(
    /** Chat completion messages in conversation order, without runtime-private fields. */
    @JsonProperty("messages") List<Object> messages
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
        private List<Object> messages;

        /**
         * Sets the {@code messages} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder messages(List<Object> value) {
            this.messages = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HistoryGetChatMessagesResult build() {
            return new HistoryGetChatMessagesResult(WireJson.required(messages, "messages"));
        }
    }
}

/**
 * Whether the session's local state directory holds durable evidence of earlier file-change tracking.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HistoryWasFileChangeTrackingActiveResult(
    /** True when file-change tracking was active in an earlier run of this session, so a resume can continue tracking without a capture gap. */
    @JsonProperty("active") Boolean active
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
        private Boolean active;

        /**
         * Sets the {@code active} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder active(Boolean value) {
            this.active = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HistoryWasFileChangeTrackingActiveResult build() {
            return new HistoryWasFileChangeTrackingActiveResult(WireJson.required(active, "active"));
        }
    }
}

/**
 * Where deferred shell output is written while the chat history is hydrated.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionHistoryGetChatMessagesParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Session filesystem directory that receives deferred shell output that is too large to return inline. */
    @JsonProperty("outputDir") String outputDir,
    /** Path separator of the session filesystem. */
    @JsonProperty("pathSeparator") String pathSeparator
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
        private String sessionId;
        private String outputDir;
        private String pathSeparator;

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
         * Sets the {@code outputDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outputDir(String value) {
            this.outputDir = value;
            return this;
        }

        /**
         * Sets the {@code pathSeparator} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pathSeparator(String value) {
            this.pathSeparator = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionHistoryGetChatMessagesParams build() {
            return new SessionHistoryGetChatMessagesParams(sessionId, WireJson.required(outputDir, "outputDir"), WireJson.required(pathSeparator, "pathSeparator"));
        }
    }
}

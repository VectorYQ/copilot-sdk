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
 * API methods for the {@code diagnostics.lifecycle} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionDiagnosticsLifecycleApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionDiagnosticsLifecycleApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reads a bounded page of retained experimental runtime lifecycle diagnostic events. The read is passive and never prepares conversation history or starts subsystem work.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<LifecycleDiagnosticsReadResult> read(SessionDiagnosticsLifecycleReadParams params) {
        return caller.invoke("session.diagnostics.lifecycle.read", RpcMapper.sessionParams(params, this.sessionId), LifecycleDiagnosticsReadResult.class);
    }

}

/**
 * One cursor-addressed page of retained experimental runtime lifecycle diagnostic events.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LifecycleDiagnosticsReadResult(
    /** Retained lifecycle diagnostic events beginning at the requested cursor. */
    @JsonProperty("events") List<LifecycleDiagnosticEvent> events,
    /** Opaque cursor for the next independent lifecycle diagnostics read. */
    @JsonProperty("cursor") String cursor,
    /** Whether the requested cursor remained within the retained activation window. */
    @JsonProperty("cursorStatus") DiagnosticCursorStatus cursorStatus,
    /** Number of events lost before this page when known. Omitted when an activation change makes the count unknowable. */
    @JsonProperty("droppedCount") Long droppedCount,
    /** Whether additional retained lifecycle diagnostic events follow this page. */
    @JsonProperty("hasMore") Boolean hasMore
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
        private List<LifecycleDiagnosticEvent> events;
        private String cursor;
        private DiagnosticCursorStatus cursorStatus;
        private Long droppedCount;
        private Boolean hasMore;

        /**
         * Sets the {@code events} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder events(List<LifecycleDiagnosticEvent> value) {
            this.events = value;
            return this;
        }

        /**
         * Sets the {@code cursor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cursor(String value) {
            this.cursor = value;
            return this;
        }

        /**
         * Sets the {@code cursorStatus} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cursorStatus(DiagnosticCursorStatus value) {
            this.cursorStatus = value;
            return this;
        }

        /**
         * Sets the {@code droppedCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder droppedCount(Long value) {
            this.droppedCount = value;
            return this;
        }

        /**
         * Sets the {@code hasMore} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hasMore(Boolean value) {
            this.hasMore = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LifecycleDiagnosticsReadResult build() {
            return new LifecycleDiagnosticsReadResult(WireJson.required(events, "events"), WireJson.required(cursor, "cursor"), WireJson.required(cursorStatus, "cursorStatus"), droppedCount,
                    WireJson.required(hasMore, "hasMore"));
        }
    }
}

/**
 * Cursor-based request for experimental runtime lifecycle diagnostic events. The default max is 100 (maximum 500); the default waitMs is zero (maximum 30000).
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionDiagnosticsLifecycleReadParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque cursor returned by an earlier lifecycle diagnostics read. Omit to start at the oldest retained event. */
    @JsonProperty("cursor") String cursor,
    /** Maximum number of events to return, from 1 through 500. Omit for 100. */
    @JsonProperty("max") Long max,
    /** Maximum time in milliseconds to wait for a new event, from 0 through 30000. */
    @JsonProperty("waitMs") Long waitMs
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
        private String cursor;
        private Long max;
        private Long waitMs;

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
         * Sets the {@code cursor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cursor(String value) {
            this.cursor = value;
            return this;
        }

        /**
         * Sets the {@code max} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder max(Long value) {
            this.max = value;
            return this;
        }

        /**
         * Sets the {@code waitMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder waitMs(Long value) {
            this.waitMs = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionDiagnosticsLifecycleReadParams build() {
            return new SessionDiagnosticsLifecycleReadParams(sessionId, cursor, max, waitMs);
        }
    }
}

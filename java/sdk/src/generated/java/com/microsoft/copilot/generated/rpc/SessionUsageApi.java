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
 * API methods for the {@code usage} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionUsageApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionUsageApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Gets accumulated usage metrics for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUsageGetMetricsResult> getMetrics() {
        return caller.invoke("session.usage.getMetrics", java.util.Map.of("sessionId", this.sessionId), SessionUsageGetMetricsResult.class);
    }

    /**
     * Internal host-only replacement of absolute code-change totals reported by a relay host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> setCodeChanges(SessionUsageSetCodeChangesParams params) {
        return caller.invoke("session.usage.setCodeChanges", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

}

/**
 * Internal absolute code-change totals reported by the owning host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionUsageSetCodeChangesParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Absolute added-line total, replacing the previous reading. */
    @JsonProperty("linesAdded") Double linesAdded,
    /** Absolute removed-line total, replacing the previous reading. */
    @JsonProperty("linesRemoved") Double linesRemoved,
    /** Absolute changed-file count; omission preserves the previous count. */
    @JsonProperty("filesCount") Double filesCount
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
        private Double linesAdded;
        private Double linesRemoved;
        private Double filesCount;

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
         * Sets the {@code linesAdded} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder linesAdded(Double value) {
            this.linesAdded = value;
            return this;
        }

        /**
         * Sets the {@code linesRemoved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder linesRemoved(Double value) {
            this.linesRemoved = value;
            return this;
        }

        /**
         * Sets the {@code filesCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder filesCount(Double value) {
            this.filesCount = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionUsageSetCodeChangesParams build() {
            return new SessionUsageSetCodeChangesParams(sessionId, WireJson.required(linesAdded, "linesAdded"), WireJson.required(linesRemoved, "linesRemoved"), filesCount);
        }
    }
}

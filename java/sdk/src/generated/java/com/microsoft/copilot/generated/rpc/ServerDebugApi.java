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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code debug} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerDebugApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerDebugApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Collects explicitly selected host diagnostics without a live session. Session identity is archive metadata only. Redacts against live process registrations and sensitive values selected from caller and child environment snapshots for this collection only. Extensions cannot call this method. IDE and SDK hosts can archive pre-collected diagnostics before session startup.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionDebugCollectLogsResult> collectLogsForHost(DebugCollectLogsForHostParams params) {
        return caller.invoke("debug.collectLogsForHost", params, SessionDebugCollectLogsResult.class);
    }

}

/**
 * Collects host diagnostics without creating or looking up a live session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record DebugCollectLogsForHostParams(
    /** Archive metadata and process-log selection identity, not a live session reference. */
    @JsonProperty("sessionId") String sessionId,
    /** Where the bundle should be written. */
    @JsonProperty("destination") Object destination,
    /** Explicit diagnostic paths and selection. No session defaults are inferred. */
    @JsonProperty("include") DebugCollectLogsInclude include,
    /** Caller-provided server-local files or directories to include. */
    @JsonProperty("additionalEntries") List<DebugCollectLogsEntry> additionalEntries,
    /** Caller environment snapshot. Only runtime-selected sensitive values affect this collection. */
    @JsonProperty("environment") Map<String, String> environment,
    /** Child environment snapshots whose selected secrets must also be redacted. Values are not registered globally. */
    @JsonProperty("additionalEnvironments") List<Map<String, String>> additionalEnvironments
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
        private Object destination;
        private DebugCollectLogsInclude include;
        private List<DebugCollectLogsEntry> additionalEntries;
        private Map<String, String> environment;
        private List<Map<String, String>> additionalEnvironments;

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
         * Sets the {@code destination} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder destination(Object value) {
            this.destination = value;
            return this;
        }

        /**
         * Sets the {@code include} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder include(DebugCollectLogsInclude value) {
            this.include = value;
            return this;
        }

        /**
         * Sets the {@code additionalEntries} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalEntries(List<DebugCollectLogsEntry> value) {
            this.additionalEntries = value;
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
         * Sets the {@code additionalEnvironments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder additionalEnvironments(List<Map<String, String>> value) {
            this.additionalEnvironments = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public DebugCollectLogsForHostParams build() {
            return new DebugCollectLogsForHostParams(WireJson.required(sessionId, "sessionId"), WireJson.required(destination, "destination"), include, additionalEntries, environment,
                    additionalEnvironments);
        }
    }
}

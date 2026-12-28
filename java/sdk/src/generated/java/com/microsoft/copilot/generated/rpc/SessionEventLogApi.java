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
 * API methods for the {@code eventLog} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionEventLogApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionEventLogApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Publishes an existing event type for an admitted controller. The runtime validates, timestamps, orders, projects, and stores the event.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionEventPublishResult> publish(SessionEventLogPublishParams params) {
        return caller.invoke("session.eventLog.publish", RpcMapper.sessionParams(params, this.sessionId), SessionEventPublishResult.class);
    }

    /**
     * Reads a batch of session events from a cursor, optionally waiting for new events. Supports tail-first reads via `direction: backward`.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionEventLogReadResult> read(SessionEventLogReadParams params) {
        return caller.invoke("session.eventLog.read", RpcMapper.sessionParams(params, this.sessionId), SessionEventLogReadResult.class);
    }

    /**
     * Returns a snapshot of the current tail cursor without consuming events.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionEventLogTailResult> tail() {
        return caller.invoke("session.eventLog.tail", java.util.Map.of("sessionId", this.sessionId), SessionEventLogTailResult.class);
    }

    /**
     * Attempts to release in-memory copies of persisted events without removing history or changing the model context. Subsequent history reads can return the same reduced payloads as a resumed session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> evict() {
        return caller.invoke("session.eventLog.evict", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Registers consumer interest in an event type for runtime gating purposes.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionEventLogRegisterInterestResult> registerInterest(SessionEventLogRegisterInterestParams params) {
        return caller.invoke("session.eventLog.registerInterest", RpcMapper.sessionParams(params, this.sessionId), SessionEventLogRegisterInterestResult.class);
    }

    /**
     * Releases a consumer's previously-registered interest in an event type.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionEventLogReleaseInterestResult> releaseInterest(SessionEventLogReleaseInterestParams params) {
        return caller.invoke("session.eventLog.releaseInterest", RpcMapper.sessionParams(params, this.sessionId), SessionEventLogReleaseInterestResult.class);
    }

}

/**
 * Publishes a controller event through the runtime-owned session log.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionEventLogPublishParams.$NullableDeserializer.class)
record SessionEventLogPublishParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Controller-assigned UUID returned to its synchronous UI caller. */
    @JsonProperty("eventId") String eventId,
    /** Existing session event type. */
    @JsonProperty("eventType") String eventType,
    /** Serialized event payload. */
    @JsonProperty("dataJson") String dataJson,
    /** Whether this event belongs only to the live event stream. */
    @JsonProperty("ephemeral") Boolean ephemeral,
    /** Optional agent attribution. */
    @JsonProperty("agentId") String agentId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionEventLogPublishParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private String eventId;
        private String eventType;
        private String dataJson;
        private Boolean ephemeral;
        private String agentId;
        private boolean $presence5;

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
         * Sets the {@code eventId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eventId(String value) {
            this.eventId = value;
            return this;
        }

        /**
         * Sets the {@code eventType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eventType(String value) {
            this.eventType = value;
            return this;
        }

        /**
         * Sets the {@code dataJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder dataJson(String value) {
            this.dataJson = value;
            return this;
        }

        /**
         * Sets the {@code ephemeral} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ephemeral(Boolean value) {
            this.ephemeral = value;
            return this;
        }

        /**
         * Sets the {@code agentId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentId(String value) {
            this.agentId = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionEventLogPublishParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence5 && agentId == null) $explicitNulls.add("agentId");
            return new SessionEventLogPublishParams(sessionId, WireJson.required(eventId, "eventId"), WireJson.required(eventType, "eventType"), WireJson.required(dataJson, "dataJson"),
                    WireJson.required(ephemeral, "ephemeral"), agentId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("agentId") && agentId == null) values.put("agentId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionEventLogPublishParams> {
        @Override
        public SessionEventLogPublishParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionEventLogPublishParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "agentId");
            return new SessionEventLogPublishParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "eventId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "eventType", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "dataJson", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ephemeral", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "agentId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Runtime acceptance of a controller event.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionEventPublishResult(
    /** The accepted event's identity. */
    @JsonProperty("eventId") String eventId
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
        private String eventId;

        /**
         * Sets the {@code eventId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder eventId(String value) {
            this.eventId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionEventPublishResult build() {
            return new SessionEventPublishResult(WireJson.required(eventId, "eventId"));
        }
    }
}

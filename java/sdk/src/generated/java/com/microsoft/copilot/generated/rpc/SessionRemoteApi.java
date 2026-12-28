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
 * API methods for the {@code remote} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionRemoteApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionRemoteApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Replaces an owned session subscription in release and restore phases. Release returns a generation so the caller can check cancellation before restore. Restore requires the same lease and generation and waits for the authoritative snapshot to apply.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpSessionLeaseResult> reattach(SessionRemoteReattachParams params) {
        return caller.invoke("session.remote.reattach", RpcMapper.sessionParams(params, this.sessionId), AhpSessionLeaseResult.class);
    }

    /**
     * Reads this caller's read-only AHP collaboration and pending-request projection, waiting after an unchanged revision.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpSessionProjectionResult> readProjection(SessionRemoteReadProjectionParams params) {
        return caller.invoke("session.remote.readProjection", RpcMapper.sessionParams(params, this.sessionId), AhpSessionProjectionResult.class);
    }

    /**
     * Submits one message through its originating trusted CLI host's request-owned admission callback. The runtime owns preparation, routing, and the admitted write.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SendResult> sendWithAdmission(SessionRemoteSendWithAdmissionParams params) {
        return caller.invoke("session.remote.sendWithAdmission", RpcMapper.sessionParams(params, this.sessionId), SendResult.class);
    }

    /**
     * Publishes composer or view state through an owned AHP session. The runtime coalesces updates and owns retries.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> publishState(SessionRemotePublishStateParams params) {
        return caller.invoke("session.remote.publishState", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Attaches runtime-owned Mission Control polling and steering to a retained session facade. SDK hosts and ACP clients can follow a cloud task without receiving a bearer token.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteAttachMissionControlResult> attachMissionControl(SessionRemoteAttachMissionControlParams params) {
        return caller.invoke("session.remote.attachMissionControl", RpcMapper.sessionParams(params, this.sessionId), RemoteAttachMissionControlResult.class);
    }

    /**
     * Waits for an attached cloud task to publish session.start. SDK hosts and ACP clients can distinguish an attached poller from a ready remote host. The caller retains timeout cleanup ownership.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteWaitForStartResult> waitForStart(SessionRemoteWaitForStartParams params) {
        return caller.invoke("session.remote.waitForStart", RpcMapper.sessionParams(params, this.sessionId), RemoteWaitForStartResult.class);
    }

    /**
     * Gets this session's runtime-registered Mission Control task URL, or null without an attachment. SDK clients can display task links without reconstructing service-specific URLs.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionRemoteGetFrontendUrlResult> getFrontendUrl() {
        return getFrontendUrl(null);
    }

    /**
     * Gets this session's runtime-registered Mission Control task URL, or null without an attachment. SDK clients can display task links without reconstructing service-specific URLs.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionRemoteGetFrontendUrlResult> getFrontendUrl(SessionRemoteGetFrontendUrlParams params) {
        return caller.invoke("session.remote.getFrontendUrl", RpcMapper.optionalSessionParams(params, this.sessionId), SessionRemoteGetFrontendUrlResult.class);
    }

    /**
     * Enables remote session export or steering.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionRemoteEnableResult> enable(SessionRemoteEnableParams params) {
        return caller.invoke("session.remote.enable", RpcMapper.sessionParams(params, this.sessionId), SessionRemoteEnableResult.class);
    }

    /**
     * Disables remote session export and steering.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable() {
        return caller.invoke("session.remote.disable", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Persists a remote-steerability change emitted by the host as a session event.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> notifySteerableChanged(SessionRemoteNotifySteerableChangedParams params) {
        return caller.invoke("session.remote.notifySteerableChanged", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

}

/**
 * Runtime generation that fences the two subscription replacement phases.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpSessionLeaseResult(
    /** Generation released or restored by this operation. */
    @JsonProperty("generation") Long generation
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
        private Long generation;

        /**
         * Sets the {@code generation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generation(Long value) {
            this.generation = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpSessionLeaseResult build() {
            return new AhpSessionLeaseResult(WireJson.required(generation, "generation"));
        }
    }
}

/**
 * A read-only host projection for clients with synchronous render paths.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpSessionProjectionResult(
    /** Monotonic revision within this attachment. */
    @JsonProperty("revision") Long revision,
    /** Serialized collaboration, approval, and pending-request snapshot. */
    @JsonProperty("snapshotJson") String snapshotJson,
    /** Whether this attachment has closed. */
    @JsonProperty("closed") Boolean closed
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
        private Long revision;
        private String snapshotJson;
        private Boolean closed;

        /**
         * Sets the {@code revision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder revision(Long value) {
            this.revision = value;
            return this;
        }

        /**
         * Sets the {@code snapshotJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder snapshotJson(String value) {
            this.snapshotJson = value;
            return this;
        }

        /**
         * Sets the {@code closed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder closed(Boolean value) {
            this.closed = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpSessionProjectionResult build() {
            return new AhpSessionProjectionResult(WireJson.required(revision, "revision"), WireJson.required(snapshotJson, "snapshotJson"), WireJson.required(closed, "closed"));
        }
    }
}

/**
 * Reports whether this call created the attachment. An existing attachment remains unchanged.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteAttachMissionControlResult(
    /** True when this call starts polling; false when the session already has an attachment. */
    @JsonProperty("started") Boolean started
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
        private Boolean started;

        /**
         * Sets the {@code started} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder started(Boolean value) {
            this.started = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteAttachMissionControlResult build() {
            return new RemoteAttachMissionControlResult(WireJson.required(started, "started"));
        }
    }
}

/**
 * Reports cloud host readiness and the existing startup error when the host did not start. The caller retains cleanup ownership.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteWaitForStartResult(
    /** True only after the attached cloud task publishes session.start. */
    @JsonProperty("started") Boolean started,
    /** Startup error when started is false; absent on success. */
    @JsonProperty("errorMessage") String errorMessage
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
        private Boolean started;
        private String errorMessage;

        /**
         * Sets the {@code started} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder started(Boolean value) {
            this.started = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorMessage(String value) {
            this.errorMessage = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteWaitForStartResult build() {
            return new RemoteWaitForStartResult(WireJson.required(started, "started"), errorMessage);
        }
    }
}

/**
 * Attaches Mission Control polling and steering to this locally retained remote-session facade. Credentials remain with the runtime owner and resolve for each request.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionRemoteAttachMissionControlParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Public facade identifier used for the host's frontend URL registration. */
    @JsonProperty("publicSessionId") String publicSessionId,
    /** Explicit Mission Control endpoint; omission derives it from the identity. */
    @JsonProperty("baseUrl") String baseUrl,
    /** Explicit frontend origin; omission derives it from the identity. */
    @JsonProperty("frontendBaseUrl") String frontendBaseUrl,
    /** Identity whose credential and endpoints the runtime resolves. */
    @JsonProperty("authInfo") AuthIdentity authInfo,
    /** Registered credential owner, when the host uses one. */
    @JsonProperty("authContextId") String authContextId,
    /** Integration identifier sent to Mission Control. */
    @JsonProperty("integrationId") String integrationId,
    /** Cloud task whose events and commands this session follows. */
    @JsonProperty("taskId") String taskId,
    /** Repository owner associated with the remote task. */
    @JsonProperty("repositoryOwner") String repositoryOwner,
    /** Repository name associated with the remote task. */
    @JsonProperty("repositoryName") String repositoryName,
    /** Previously observed events, including events excluded from replay. */
    @JsonProperty("observedEventsJson") String observedEventsJson,
    /** Whether this facade permits steering. */
    @JsonProperty("remoteSteerable") Boolean remoteSteerable,
    /** Poll interval in milliseconds; omission uses the runtime default. */
    @JsonProperty("pollIntervalMs") Long pollIntervalMs,
    /** Whether the attachment provides remote JSON-RPC commands. */
    @JsonProperty("rpcEnabled") Boolean rpcEnabled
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
        private String publicSessionId;
        private String baseUrl;
        private String frontendBaseUrl;
        private AuthIdentity authInfo;
        private String authContextId;
        private String integrationId;
        private String taskId;
        private String repositoryOwner;
        private String repositoryName;
        private String observedEventsJson;
        private Boolean remoteSteerable;
        private Long pollIntervalMs;
        private Boolean rpcEnabled;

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
         * Sets the {@code publicSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder publicSessionId(String value) {
            this.publicSessionId = value;
            return this;
        }

        /**
         * Sets the {@code baseUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder baseUrl(String value) {
            this.baseUrl = value;
            return this;
        }

        /**
         * Sets the {@code frontendBaseUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder frontendBaseUrl(String value) {
            this.frontendBaseUrl = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(AuthIdentity value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Sets the {@code authContextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authContextId(String value) {
            this.authContextId = value;
            return this;
        }

        /**
         * Sets the {@code integrationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder integrationId(String value) {
            this.integrationId = value;
            return this;
        }

        /**
         * Sets the {@code taskId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder taskId(String value) {
            this.taskId = value;
            return this;
        }

        /**
         * Sets the {@code repositoryOwner} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repositoryOwner(String value) {
            this.repositoryOwner = value;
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
            return this;
        }

        /**
         * Sets the {@code observedEventsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder observedEventsJson(String value) {
            this.observedEventsJson = value;
            return this;
        }

        /**
         * Sets the {@code remoteSteerable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder remoteSteerable(Boolean value) {
            this.remoteSteerable = value;
            return this;
        }

        /**
         * Sets the {@code pollIntervalMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pollIntervalMs(Long value) {
            this.pollIntervalMs = value;
            return this;
        }

        /**
         * Sets the {@code rpcEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder rpcEnabled(Boolean value) {
            this.rpcEnabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionRemoteAttachMissionControlParams build() {
            return new SessionRemoteAttachMissionControlParams(sessionId, WireJson.required(publicSessionId, "publicSessionId"), baseUrl, frontendBaseUrl, WireJson.required(authInfo, "authInfo"),
                    authContextId, WireJson.required(integrationId, "integrationId"), WireJson.required(taskId, "taskId"), repositoryOwner, repositoryName,
                    WireJson.required(observedEventsJson, "observedEventsJson"), WireJson.required(remoteSteerable, "remoteSteerable"), pollIntervalMs, WireJson.required(rpcEnabled, "rpcEnabled"));
        }
    }
}

/**
 * Publishes this client's collaboration state through the AHP host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionRemotePublishStateParams.$NullableDeserializer.class)
record SessionRemotePublishStateParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Latest composer text, when the composer changes. */
    @JsonProperty("draftText") String draftText,
    /** Serialized peer view, when the visible surfaces change. */
    @JsonProperty("viewJson") String viewJson,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionRemotePublishStateParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String draftText;
        private boolean $presence1;
        private String viewJson;
        private boolean $presence2;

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
         * Sets the {@code draftText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder draftText(String value) {
            this.draftText = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code viewJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder viewJson(String value) {
            this.viewJson = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionRemotePublishStateParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && draftText == null) $explicitNulls.add("draftText");
            if ($presence2 && viewJson == null) $explicitNulls.add("viewJson");
            return new SessionRemotePublishStateParams(sessionId, draftText, viewJson, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("draftText") && draftText == null) values.put("draftText", null);
        if ($explicitNulls.contains("viewJson") && viewJson == null) values.put("viewJson", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionRemotePublishStateParams> {
        @Override
        public SessionRemotePublishStateParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionRemotePublishStateParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "draftText", "viewJson");
            return new SessionRemotePublishStateParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "draftText", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "viewJson", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Reads the host-owned collaboration and pending-request projection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionRemoteReadProjectionParams.$NullableDeserializer.class)
record SessionRemoteReadProjectionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Last observed revision. An unchanged projection waits for an update. */
    @JsonProperty("afterRevision") Long afterRevision,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionRemoteReadProjectionParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Long afterRevision;
        private boolean $presence1;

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
         * Sets the {@code afterRevision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder afterRevision(Long value) {
            this.afterRevision = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionRemoteReadProjectionParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && afterRevision == null) $explicitNulls.add("afterRevision");
            return new SessionRemoteReadProjectionParams(sessionId, afterRevision, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("afterRevision") && afterRevision == null) values.put("afterRevision", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionRemoteReadProjectionParams> {
        @Override
        public SessionRemoteReadProjectionParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionRemoteReadProjectionParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "afterRevision");
            return new SessionRemoteReadProjectionParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "afterRevision", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), $explicitNulls);
        }
    }
}

/**
 * Request for one phase of replacing an attached session's transport subscription.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionRemoteReattachParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Release or restore operation for the caller's attachment lease. */
    @JsonProperty("phase") Object phase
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
        private Object phase;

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
         * Sets the {@code phase} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder phase(Object value) {
            this.phase = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionRemoteReattachParams build() {
            return new SessionRemoteReattachParams(sessionId, WireJson.required(phase, "phase"));
        }
    }
}

/**
 * One trusted CLI host's message and its invocation-local admission identity.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionRemoteSendWithAdmissionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque identity registered by the originating client before this request. */
    @JsonProperty("admissionId") String admissionId,
    /** Serialized canonical SendRequest, including clientTurnId and all supplied message options.
The runtime validates these options and owns their preparation and routing. */
    @JsonProperty("requestJson") String requestJson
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
        private String admissionId;
        private String requestJson;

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
         * Sets the {@code admissionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder admissionId(String value) {
            this.admissionId = value;
            return this;
        }

        /**
         * Sets the {@code requestJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestJson(String value) {
            this.requestJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionRemoteSendWithAdmissionParams build() {
            return new SessionRemoteSendWithAdmissionParams(sessionId, WireJson.required(admissionId, "admissionId"), WireJson.required(requestJson, "requestJson"));
        }
    }
}

/**
 * Waits for the attached cloud task to publish session.start. Does not create a task or shut down the retained session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionRemoteWaitForStartParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Maximum wait in milliseconds; omission uses the cloud startup default. */
    @JsonProperty("timeoutMs") Long timeoutMs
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
        private Long timeoutMs;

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
         * Sets the {@code timeoutMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder timeoutMs(Long value) {
            this.timeoutMs = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionRemoteWaitForStartParams build() {
            return new SessionRemoteWaitForStartParams(sessionId, timeoutMs);
        }
    }
}

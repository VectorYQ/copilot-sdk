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
 * API methods for the {@code ahp.connections} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerAhpConnectionsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAhpConnectionsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Creates a session at the remote AHP source and returns its refreshed catalog state. This does not create a local SDK attachment.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionCreateSessionResult> createSession(AhpConnectionsCreateSessionParams params) {
        return caller.invoke("ahp.connections.createSession", params, AhpConnectionCreateSessionResult.class);
    }

    /**
     * Selects a source catalog session without subscribing to its complete state. A null summary means no session matched.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionSelectSessionResult> selectSession(AhpConnectionsSelectSessionParams params) {
        return caller.invoke("ahp.connections.selectSession", params, AhpConnectionSelectSessionResult.class);
    }

    /**
     * Disposes a session at the remote source for every attached client. This is not a local SDK detach.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> disposeSession(AhpConnectionsDisposeSessionParams params) {
        return caller.invoke("ahp.connections.disposeSession", params, Void.class);
    }

    /**
     * Creates an inert outgoing AHP connection owned by this admitted SDK connection. Uses the account of the named session that this connection owns, else the connection's original auth owner or server auth context. Never accepts a setup bearer.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionStateResult> create(AhpConnectionsCreateParams params) {
        return caller.invoke("ahp.connections.create", params, AhpConnectionStateResult.class);
    }

    /**
     * Attaches a runtime-owned SDK session facade to a session on the caller's outgoing AHP connection. Session state, history, approvals, and turn lifetimes stay in the runtime.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpSessionAttachResult> attachSession(AhpConnectionsAttachSessionParams params) {
        return caller.invoke("ahp.connections.attachSession", params, AhpSessionAttachResult.class);
    }

    /**
     * Releases the caller's AHP session facade, settles pending requests, and releases its subscription without disposing the host session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> detachSession(AhpConnectionsDetachSessionParams params) {
        return caller.invoke("ahp.connections.detachSession", params, Void.class);
    }

    /**
     * Connects and initializes an owned outgoing AHP connection. Connection errors remain in the returned state.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionStateResult> connect(AhpConnectionsConnectParams params) {
        return caller.invoke("ahp.connections.connect", params, AhpConnectionStateResult.class);
    }

    /**
     * Reconnects the same outgoing client and restores its active subscriptions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionStateResult> reconnect(AhpConnectionsReconnectParams params) {
        return caller.invoke("ahp.connections.reconnect", params, AhpConnectionStateResult.class);
    }

    /**
     * Refreshes the outgoing connection's session catalog.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionStateResult> refresh(AhpConnectionsRefreshParams params) {
        return caller.invoke("ahp.connections.refresh", params, AhpConnectionStateResult.class);
    }

    /**
     * Authenticates pending protected resources with this connection's renewable account-bound credential. Reports failures per resource.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<List<AhpConnectionResourceAuthResult>> authenticate(AhpConnectionsAuthenticateParams params) {
        return caller.invoke("ahp.connections.authenticate", params, RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, AhpConnectionResourceAuthResult.class));
    }

    /**
     * Waits for the next connection-owned event batch. Only one reader may wait at a time. Disposal releases the waiter.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionReadEventsResult> readEvents(AhpConnectionsReadEventsParams params) {
        return caller.invoke("ahp.connections.readEvents", params, AhpConnectionReadEventsResult.class);
    }

    /**
     * Disposes an owned outgoing connection, cancels its protocol work, and releases its subscriptions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> dispose(AhpConnectionsDisposeParams params) {
        return caller.invoke("ahp.connections.dispose", params, Void.class);
    }

}

/**
 * A session created at the remote source and its refreshed connection snapshot.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionCreateSessionResult(
    /** Remote AHP session URI. */
    @JsonProperty("uri") String uri,
    /** Connection state after the source refreshed its catalog. */
    @JsonProperty("stateJson") String stateJson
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
        private String uri;
        private String stateJson;

        /**
         * Sets the {@code uri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder uri(String value) {
            this.uri = value;
            return this;
        }

        /**
         * Sets the {@code stateJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder stateJson(String value) {
            this.stateJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionCreateSessionResult build() {
            return new AhpConnectionCreateSessionResult(WireJson.required(uri, "uri"), WireJson.required(stateJson, "stateJson"));
        }
    }
}

/**
 * Seeds a model selection on a newly created AHP session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionModelSelection(
    /** Host-advertised model identifier. */
    @JsonProperty("id") String id,
    /** Provider-defined model configuration. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Map<String, Object> config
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
        private String id;
        private Map<String, Object> config;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Map<String, Object> value) {
            this.config = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionModelSelection build() {
            return new AhpConnectionModelSelection(WireJson.required(id, "id"), config);
        }
    }
}

/**
 * Seeds project provisioning on a newly created AHP session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpConnectionProjectOptions.$NullableDeserializer.class)
record AhpConnectionProjectOptions(
    /** Credential-free HTTPS clone URL. */
    @JsonProperty("cloneUrl") String cloneUrl,
    /** Optional branch for the session worktree. */
    @JsonProperty("baseBranch") String baseBranch,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpConnectionProjectOptions { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String cloneUrl;
        private String baseBranch;
        private boolean $presence1;

        /**
         * Sets the {@code cloneUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cloneUrl(String value) {
            this.cloneUrl = value;
            return this;
        }

        /**
         * Sets the {@code baseBranch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseBranch(String value) {
            this.baseBranch = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionProjectOptions build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && baseBranch == null) $explicitNulls.add("baseBranch");
            return new AhpConnectionProjectOptions(WireJson.required(cloneUrl, "cloneUrl"), baseBranch, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("baseBranch") && baseBranch == null) values.put("baseBranch", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpConnectionProjectOptions> {
        @Override
        public AhpConnectionProjectOptions deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpConnectionProjectOptions.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "baseBranch");
            return new AhpConnectionProjectOptions(WireJson.readProperty(context, tree, "cloneUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "baseBranch", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Events admitted for this connection, in protocol order.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionReadEventsResult(
    /** The next queued events. Empty only after disposal. */
    @JsonProperty("events") List<Object> events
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
        private List<Object> events;

        /**
         * Sets the {@code events} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder events(List<Object> value) {
            this.events = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionReadEventsResult build() {
            return new AhpConnectionReadEventsResult(WireJson.required(events, "events"));
        }
    }
}

/**
 * The outcome for one protected resource.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpConnectionResourceAuthResult.$NullableDeserializer.class)
record AhpConnectionResourceAuthResult(
    /** Protected resource URI. */
    @JsonProperty("resource") String resource,
    /** Whether the host accepted the credential. */
    @JsonProperty("ok") Boolean ok,
    /** Failure detail when the host rejected the credential. */
    @JsonProperty("error") String error,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpConnectionResourceAuthResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String resource;
        private Boolean ok;
        private String error;
        private boolean $presence2;

        /**
         * Sets the {@code resource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resource(String value) {
            this.resource = value;
            return this;
        }

        /**
         * Sets the {@code ok} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ok(Boolean value) {
            this.ok = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionResourceAuthResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && error == null) $explicitNulls.add("error");
            return new AhpConnectionResourceAuthResult(WireJson.required(resource, "resource"), WireJson.required(ok, "ok"), error, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("error") && error == null) values.put("error", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpConnectionResourceAuthResult> {
        @Override
        public AhpConnectionResourceAuthResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpConnectionResourceAuthResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "error");
            return new AhpConnectionResourceAuthResult(WireJson.readProperty(context, tree, "resource", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ok", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The selected source catalog row.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionSelectSessionResult(
    /** Serialized AHP session summary, or null when no row matches. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("summaryJson") String summaryJson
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
        private String summaryJson;
        private boolean $presence0;

        /**
         * Sets the {@code summaryJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder summaryJson(String value) {
            this.summaryJson = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionSelectSessionResult build() {
            return new AhpConnectionSelectSessionResult(WireJson.required(summaryJson, "summaryJson", $presence0));
        }
    }
}

/**
 * Options understood by the remote AHP session source.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpConnectionSessionOptions.$NullableDeserializer.class)
record AhpConnectionSessionOptions(
    /** Host-advertised agent provider. */
    @JsonProperty("provider") String provider,
    /** Initial model selection. */
    @JsonProperty("model") AhpConnectionModelSelection model,
    /** Agent-specific initial configuration. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Map<String, Object> config,
    /** Directory on the remote host. Omission uses its default. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Optional project to provision before session creation. */
    @JsonProperty("project") AhpConnectionProjectOptions project,
    /** UUID for the created session. Omission picks a fresh one. A Mission Control multiplayer
task passes its allocated root session ID, which other participants' clients bind to. */
    @JsonProperty("sessionId") String sessionId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpConnectionSessionOptions { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String provider;
        private boolean $presence0;
        private AhpConnectionModelSelection model;
        private boolean $presence1;
        private Map<String, Object> config;
        private String workingDirectory;
        private boolean $presence3;
        private AhpConnectionProjectOptions project;
        private boolean $presence4;
        private String sessionId;
        private boolean $presence5;

        /**
         * Sets the {@code provider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder provider(String value) {
            this.provider = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder model(AhpConnectionModelSelection value) {
            this.model = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Map<String, Object> value) {
            this.config = value;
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
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code project} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder project(AhpConnectionProjectOptions value) {
            this.project = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionSessionOptions build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && provider == null) $explicitNulls.add("provider");
            if ($presence1 && model == null) $explicitNulls.add("model");
            if ($presence3 && workingDirectory == null) $explicitNulls.add("workingDirectory");
            if ($presence4 && project == null) $explicitNulls.add("project");
            if ($presence5 && sessionId == null) $explicitNulls.add("sessionId");
            return new AhpConnectionSessionOptions(provider, model, config, workingDirectory, project, sessionId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("provider") && provider == null) values.put("provider", null);
        if ($explicitNulls.contains("model") && model == null) values.put("model", null);
        if ($explicitNulls.contains("workingDirectory") && workingDirectory == null) values.put("workingDirectory", null);
        if ($explicitNulls.contains("project") && project == null) values.put("project", null);
        if ($explicitNulls.contains("sessionId") && sessionId == null) values.put("sessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpConnectionSessionOptions> {
        @Override
        public AhpConnectionSessionOptions deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpConnectionSessionOptions.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "provider", "model", "workingDirectory", "project", "sessionId");
            return new AhpConnectionSessionOptions(WireJson.readProperty(context, tree, "provider", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "model", new com.fasterxml.jackson.core.type.TypeReference<AhpConnectionModelSelection>() {}), WireJson.readProperty(context, tree, "config", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "project", new com.fasterxml.jackson.core.type.TypeReference<AhpConnectionProjectOptions>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The connection's current protocol snapshot and negotiated client identity.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionStateResult(
    /** Opaque connection identifier scoped to the originating SDK connection. */
    @JsonProperty("connectionId") String connectionId,
    /** Serialized AHP relay state, including its monotonic revision. */
    @JsonProperty("stateJson") String stateJson,
    /** Effective client identity, including any Mission Control assignment. */
    @JsonProperty("clientId") String clientId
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
        private String connectionId;
        private String stateJson;
        private String clientId;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Sets the {@code stateJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder stateJson(String value) {
            this.stateJson = value;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionStateResult build() {
            return new AhpConnectionStateResult(WireJson.required(connectionId, "connectionId"), WireJson.required(stateJson, "stateJson"), WireJson.required(clientId, "clientId"));
        }
    }
}

/**
 * Attaches a runtime session facade to an existing AHP session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsAttachSessionParams(
    /** Connection returned by ahp.connections.create, owned by this caller. */
    @JsonProperty("connectionId") String connectionId,
    /** Session URI advertised by that connection's host. */
    @JsonProperty("sessionUri") String sessionUri,
    /** Serialized session options. The runtime retains its existing auth owner. */
    @JsonProperty("optionsJson") String optionsJson,
    /** Controller working directory used only by local UI services. */
    @JsonProperty("processWorkingDirectory") String processWorkingDirectory,
    /** Controller feature service configuration, without live native handles. */
    @JsonProperty("featureFlagServiceJson") String featureFlagServiceJson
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
        private String connectionId;
        private String sessionUri;
        private String optionsJson;
        private String processWorkingDirectory;
        private String featureFlagServiceJson;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionUri(String value) {
            this.sessionUri = value;
            return this;
        }

        /**
         * Sets the {@code optionsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder optionsJson(String value) {
            this.optionsJson = value;
            return this;
        }

        /**
         * Sets the {@code processWorkingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder processWorkingDirectory(String value) {
            this.processWorkingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code featureFlagServiceJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder featureFlagServiceJson(String value) {
            this.featureFlagServiceJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsAttachSessionParams build() {
            return new AhpConnectionsAttachSessionParams(WireJson.required(connectionId, "connectionId"), WireJson.required(sessionUri, "sessionUri"), WireJson.required(optionsJson, "optionsJson"),
                    WireJson.required(processWorkingDirectory, "processWorkingDirectory"), WireJson.required(featureFlagServiceJson, "featureFlagServiceJson"));
        }
    }
}

/**
 * Authenticates pending protected resources with the connection's renewable credential source.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsAuthenticateParams(
    /** Opaque connection identifier. */
    @JsonProperty("connectionId") String connectionId,
    /** Additional resources to authenticate. An omitted list is empty. */
    @JsonProperty("extraResources") List<String> extraResources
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
        private String connectionId;
        private List<String> extraResources;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Sets the {@code extraResources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder extraResources(List<String> value) {
            this.extraResources = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsAuthenticateParams build() {
            return new AhpConnectionsAuthenticateParams(WireJson.required(connectionId, "connectionId"), extraResources);
        }
    }
}

/**
 * Selects an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsConnectParams(
    /** Opaque identifier returned by ahp.connections.create. */
    @JsonProperty("connectionId") String connectionId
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
        private String connectionId;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsConnectParams build() {
            return new AhpConnectionsConnectParams(WireJson.required(connectionId, "connectionId"));
        }
    }
}

/**
 * Creates an inert outgoing connection under the named owned session's account, else the caller's original auth owner or server auth context.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpConnectionsCreateParams.$NullableDeserializer.class)
record AhpConnectionsCreateParams(
    /** The one transport this connection uses. */
    @JsonProperty("transport") Object transport,
    /** Optional stable client identity. Omission uses Mission Control's assigned identity or the engine default. */
    @JsonProperty("clientId") String clientId,
    /** Optional connection-owned diagnostic log created before authentication. */
    @JsonProperty("logId") String logId,
    /** A session this SDK connection owns. Its account supplies the GitHub credential. Omission selects the original owner or server auth context. */
    @JsonProperty("sessionId") String sessionId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpConnectionsCreateParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private Object transport;
        private String clientId;
        private boolean $presence1;
        private String logId;
        private boolean $presence2;
        private String sessionId;
        private boolean $presence3;

        /**
         * Sets the {@code transport} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder transport(Object value) {
            this.transport = value;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code logId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder logId(String value) {
            this.logId = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsCreateParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && clientId == null) $explicitNulls.add("clientId");
            if ($presence2 && logId == null) $explicitNulls.add("logId");
            if ($presence3 && sessionId == null) $explicitNulls.add("sessionId");
            return new AhpConnectionsCreateParams(WireJson.required(transport, "transport"), clientId, logId, sessionId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("clientId") && clientId == null) values.put("clientId", null);
        if ($explicitNulls.contains("logId") && logId == null) values.put("logId", null);
        if ($explicitNulls.contains("sessionId") && sessionId == null) values.put("sessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpConnectionsCreateParams> {
        @Override
        public AhpConnectionsCreateParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpConnectionsCreateParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "clientId", "logId", "sessionId");
            return new AhpConnectionsCreateParams(WireJson.readProperty(context, tree, "transport", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "clientId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "logId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Creates a session at the remote source, not a local SDK attachment.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpConnectionsCreateSessionParams.$NullableDeserializer.class)
record AhpConnectionsCreateSessionParams(
    /** Owned outgoing connection identifier. */
    @JsonProperty("connectionId") String connectionId,
    /** Optional initial turn text. */
    @JsonProperty("text") String text,
    /** Source-side creation options. */
    @JsonProperty("options") AhpConnectionSessionOptions options,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpConnectionsCreateSessionParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String connectionId;
        private String text;
        private boolean $presence1;
        private AhpConnectionSessionOptions options;
        private boolean $presence2;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code options} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder options(AhpConnectionSessionOptions value) {
            this.options = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsCreateSessionParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && text == null) $explicitNulls.add("text");
            if ($presence2 && options == null) $explicitNulls.add("options");
            return new AhpConnectionsCreateSessionParams(WireJson.required(connectionId, "connectionId"), text, options, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("text") && text == null) values.put("text", null);
        if ($explicitNulls.contains("options") && options == null) values.put("options", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpConnectionsCreateSessionParams> {
        @Override
        public AhpConnectionsCreateSessionParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpConnectionsCreateSessionParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "text", "options");
            return new AhpConnectionsCreateSessionParams(WireJson.readProperty(context, tree, "connectionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "text", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "options", new com.fasterxml.jackson.core.type.TypeReference<AhpConnectionSessionOptions>() {}), $explicitNulls);
        }
    }
}

/**
 * Releases this caller's runtime facade without disposing the host's session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsDetachSessionParams(
    /** Runtime session identity returned by ahp.connections.attachSession. */
    @JsonProperty("sessionId") String sessionId,
    /** Lease returned to this facade by attachSession. */
    @JsonProperty("attachmentId") String attachmentId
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
        private String sessionId;
        private String attachmentId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code attachmentId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachmentId(String value) {
            this.attachmentId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsDetachSessionParams build() {
            return new AhpConnectionsDetachSessionParams(WireJson.required(sessionId, "sessionId"), WireJson.required(attachmentId, "attachmentId"));
        }
    }
}

/**
 * Selects an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsDisposeParams(
    /** Opaque identifier returned by ahp.connections.create. */
    @JsonProperty("connectionId") String connectionId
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
        private String connectionId;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsDisposeParams build() {
            return new AhpConnectionsDisposeParams(WireJson.required(connectionId, "connectionId"));
        }
    }
}

/**
 * Disposes a remote source session for every attached client.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsDisposeSessionParams(
    /** Owned outgoing connection identifier. */
    @JsonProperty("connectionId") String connectionId,
    /** Remote AHP session URI. */
    @JsonProperty("sessionUri") String sessionUri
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
        private String connectionId;
        private String sessionUri;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionUri(String value) {
            this.sessionUri = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsDisposeSessionParams build() {
            return new AhpConnectionsDisposeSessionParams(WireJson.required(connectionId, "connectionId"), WireJson.required(sessionUri, "sessionUri"));
        }
    }
}

/**
 * Selects an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsReadEventsParams(
    /** Opaque identifier returned by ahp.connections.create. */
    @JsonProperty("connectionId") String connectionId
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
        private String connectionId;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsReadEventsParams build() {
            return new AhpConnectionsReadEventsParams(WireJson.required(connectionId, "connectionId"));
        }
    }
}

/**
 * Selects an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsReconnectParams(
    /** Opaque identifier returned by ahp.connections.create. */
    @JsonProperty("connectionId") String connectionId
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
        private String connectionId;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsReconnectParams build() {
            return new AhpConnectionsReconnectParams(WireJson.required(connectionId, "connectionId"));
        }
    }
}

/**
 * Selects an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionsRefreshParams(
    /** Opaque identifier returned by ahp.connections.create. */
    @JsonProperty("connectionId") String connectionId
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
        private String connectionId;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsRefreshParams build() {
            return new AhpConnectionsRefreshParams(WireJson.required(connectionId, "connectionId"));
        }
    }
}

/**
 * Selects a remote source session without opening a session subscription.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpConnectionsSelectSessionParams.$NullableDeserializer.class)
record AhpConnectionsSelectSessionParams(
    /** Owned outgoing connection identifier. */
    @JsonProperty("connectionId") String connectionId,
    /** Optional session identifier. Omission selects the host's default session. */
    @JsonProperty("sessionId") String sessionId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpConnectionsSelectSessionParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String connectionId;
        private String sessionId;
        private boolean $presence1;

        /**
         * Sets the {@code connectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder connectionId(String value) {
            this.connectionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionsSelectSessionParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && sessionId == null) $explicitNulls.add("sessionId");
            return new AhpConnectionsSelectSessionParams(WireJson.required(connectionId, "connectionId"), sessionId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sessionId") && sessionId == null) values.put("sessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpConnectionsSelectSessionParams> {
        @Override
        public AhpConnectionsSelectSessionParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpConnectionsSelectSessionParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sessionId");
            return new AhpConnectionsSelectSessionParams(WireJson.readProperty(context, tree, "connectionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A registered runtime session and its independent attachment lease.
Read session.remote.readProjection before using host state.
The first read waits for subscription readiness and reports initialization errors.
Release the lease if initialization fails.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpSessionAttachResult(
    /** Runtime identity, distinct from the host's AHP URI. */
    @JsonProperty("sessionId") String sessionId,
    /** Lease for independent facade teardown on this SDK connection. */
    @JsonProperty("attachmentId") String attachmentId,
    /** Host metadata used for the SDK attachment. */
    @JsonProperty("metadata") AhpSessionMetadata metadata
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
        private String sessionId;
        private String attachmentId;
        private AhpSessionMetadata metadata;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code attachmentId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachmentId(String value) {
            this.attachmentId = value;
            return this;
        }

        /**
         * Sets the {@code metadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder metadata(AhpSessionMetadata value) {
            this.metadata = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpSessionAttachResult build() {
            return new AhpSessionAttachResult(WireJson.required(sessionId, "sessionId"), WireJson.required(attachmentId, "attachmentId"), WireJson.required(metadata, "metadata"));
        }
    }
}

/**
 * Host timestamps and title for the attached session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AhpSessionMetadata.$NullableDeserializer.class)
record AhpSessionMetadata(
    /** Runtime identity used by all standard session methods. */
    @JsonProperty("sessionId") String sessionId,
    /** Host creation time in ISO 8601 format. */
    @JsonProperty("startTime") String startTime,
    /** Host modification time in ISO 8601 format. */
    @JsonProperty("modifiedTime") String modifiedTime,
    /** Host session title. */
    @JsonProperty("summary") String summary,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AhpSessionMetadata { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String sessionId;
        private String startTime;
        private String modifiedTime;
        private String summary;
        private boolean $presence3;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code startTime} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder startTime(String value) {
            this.startTime = value;
            return this;
        }

        /**
         * Sets the {@code modifiedTime} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modifiedTime(String value) {
            this.modifiedTime = value;
            return this;
        }

        /**
         * Sets the {@code summary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder summary(String value) {
            this.summary = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpSessionMetadata build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && summary == null) $explicitNulls.add("summary");
            return new AhpSessionMetadata(WireJson.required(sessionId, "sessionId"), WireJson.required(startTime, "startTime"), WireJson.required(modifiedTime, "modifiedTime"), summary,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("summary") && summary == null) values.put("summary", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AhpSessionMetadata> {
        @Override
        public AhpSessionMetadata deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AhpSessionMetadata.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "summary");
            return new AhpSessionMetadata(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "startTime", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "modifiedTime", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "summary", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

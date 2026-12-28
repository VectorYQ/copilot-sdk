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
 * API methods for the {@code connectors} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionConnectorsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code connectors.gitHubCliAuthorization} sub-namespace. */
    final SessionConnectorsGitHubCliAuthorizationApi gitHubCliAuthorization;

    /** @param caller the RPC transport function */
    SessionConnectorsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.gitHubCliAuthorization = new SessionConnectorsGitHubCliAuthorizationApi(caller, sessionId);
    }

    /**
     * Returns feature availability and bounded polling limits for the EXPERIMENTAL session connector API. This method never performs a Connector service request.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionConnectorsGetCapabilitiesResult> getCapabilities() {
        return caller.invoke("session.connectors.getCapabilities", java.util.Map.of("sessionId", this.sessionId), SessionConnectorsGetCapabilitiesResult.class);
    }

    /**
     * Returns the session account selection, or null.
     *
     * @return a future that completes with the {@code ConnectorSessionAccount} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ConnectorSessionAccount> getAccount() {
        return caller.invoke("session.connectors.getAccount", java.util.Map.of("sessionId", this.sessionId), ConnectorSessionAccount.class);
    }

    /**
     * Returns authoritative session Connector state from current availability, pinned account selection, cached catalog, and live MCP projection without performing a Connector service request.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionConnectorsGetStatusResult> getStatus() {
        return caller.invoke("session.connectors.getStatus", java.util.Map.of("sessionId", this.sessionId), SessionConnectorsGetStatusResult.class);
    }

    /**
     * Returns the cached Connector catalog for the pinned opaque account selection, fetching it only when this session has no cached catalog.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionConnectorsListResult> list(SessionConnectorsListParams params) {
        return caller.invoke("session.connectors.list", RpcMapper.sessionParams(params, this.sessionId), SessionConnectorsListResult.class);
    }

    /**
     * Refreshes and validates the Connector catalog for the pinned opaque account selection.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionConnectorsRefreshResult> refresh(SessionConnectorsRefreshParams params) {
        return caller.invoke("session.connectors.refresh", RpcMapper.sessionParams(params, this.sessionId), SessionConnectorsRefreshResult.class);
    }

    /**
     * Initiates an idempotent Connector connection request without opening a browser. Returns connected when the service is immediately authoritative, consent_required with a validated URL, or pending with an opaque continuation ID.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ConnectorConnectResult> connect(SessionConnectorsConnectParams params) {
        return caller.invoke("session.connectors.connect", RpcMapper.sessionParams(params, this.sessionId), ConnectorConnectResult.class);
    }

    /**
     * Re-initiates an idempotent Connector connection request without browser or UI effects, with the same typed outcomes as connect.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ConnectorConnectResult> reconnect(SessionConnectorsReconnectParams params) {
        return caller.invoke("session.connectors.reconnect", RpcMapper.sessionParams(params, this.sessionId), ConnectorConnectResult.class);
    }

    /**
     * Continues a pending Connector connection with caller-supplied attempt, interval, and deadline bounds. The runtime never opens the returned consent URL.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ConnectorConnectResult> continueConnection(SessionConnectorsContinueConnectionParams params) {
        return caller.invoke("session.connectors.continueConnection", RpcMapper.sessionParams(params, this.sessionId), ConnectorConnectResult.class);
    }

    /**
     * Disconnects one Connector for the pinned opaque account selection, refreshes the authoritative catalog, and removes its session-owned MCP projection.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionConnectorsDisconnectResult> disconnect(SessionConnectorsDisconnectParams params) {
        return caller.invoke("session.connectors.disconnect", RpcMapper.sessionParams(params, this.sessionId), SessionConnectorsDisconnectResult.class);
    }

    /**
     * Reconciles the authoritative cached or freshly requested Connector catalog into the session Connector MCP projection and returns live status.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionConnectorsReconcileResult> reconcile(SessionConnectorsReconcileParams params) {
        return caller.invoke("session.connectors.reconcile", RpcMapper.sessionParams(params, this.sessionId), SessionConnectorsReconcileResult.class);
    }

    /**
     * Reconciles a fresh authoritative Connector catalog during startup. The shared deadline fails unfinished server starts individually; catalog, admission, and structural failures withdraw the Connector projection.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ConnectorStatus> reconcileForStartup(SessionConnectorsReconcileForStartupParams params) {
        return caller.invoke("session.connectors.reconcileForStartup", RpcMapper.sessionParams(params, this.sessionId), ConnectorStatus.class);
    }

    /**
     * Removes the runtime-owned Connector MCP projection without changing service-side connections.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ConnectorStatus> withdrawProjection() {
        return caller.invoke("session.connectors.withdrawProjection", java.util.Map.of("sessionId", this.sessionId), ConnectorStatus.class);
    }

}

/**
 * Pins a Connector operation to one host-owned GitHub account through its opaque selection ID. Provider tokens are never accepted.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsReconcileForStartupParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque account selection ID previously returned by an account discovery API. */
    @JsonProperty("accountId") String accountId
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
        private String accountId;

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
         * Sets the {@code accountId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder accountId(String value) {
            this.accountId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsReconcileForStartupParams build() {
            return new SessionConnectorsReconcileForStartupParams(sessionId, WireJson.required(accountId, "accountId"));
        }
    }
}

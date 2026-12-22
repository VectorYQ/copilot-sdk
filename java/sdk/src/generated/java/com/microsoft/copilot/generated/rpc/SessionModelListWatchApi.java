/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code model.listWatch} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionModelListWatchApi {

    private static final com.fasterxml.jackson.databind.ObjectMapper MAPPER = RpcMapper.INSTANCE;

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionModelListWatchApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Opens a model-list watch for the calling connection. The runtime keeps the watch's refresh generation, account ownership, retries, and Copilot Free activation, and refreshes the catalog when the session's credentials, providers, or settings change. Only the connection that opened a watch can use it, and the watch ends when that connection closes. Extensions cannot open a watch.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchOpenResult> open() {
        return caller.invoke("session.model.listWatch.open", java.util.Map.of("sessionId", this.sessionId), ModelListWatchOpenResult.class);
    }

    /**
     * Sets the provider context and command-line model that select the watch's catalog. A changed provider context or model starts a new generation, so earlier outcomes are not published. An unresolvable provider context rejects the request and leaves the context unchanged.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> updateContext(SessionModelListWatchUpdateContextParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.listWatch.updateContext", _p, Void.class);
    }

    /**
     * Refreshes the watch's catalog and returns the generation and the outcome it committed. With expectedSelectionId, the runtime waits for that account's credentials and retries a catalog that another account listed. Other refreshes retry such a catalog in the background and publish the result through nextOutcome.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchRefreshResult> refresh(SessionModelListWatchRefreshParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.listWatch.refresh", _p, ModelListWatchRefreshResult.class);
    }

    /**
     * Waits for the next outcome that the runtime publishes for the watch's current generation, including refreshes that credential, provider, or settings changes start. Returns no publication when the watch closes.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchNextOutcomeResult> nextOutcome(SessionModelListWatchNextOutcomeParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.listWatch.nextOutcome", _p, ModelListWatchNextOutcomeResult.class);
    }

    /**
     * Starts polling the catalog until the account lists Copilot Free models, for at most three attempts. Statuses arrive through nextActivationStatus. Returns started false when an activation for the watch is already running.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchStartCopilotFreeActivationResult> startCopilotFreeActivation(SessionModelListWatchStartCopilotFreeActivationParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.listWatch.startCopilotFreeActivation", _p, ModelListWatchStartCopilotFreeActivationResult.class);
    }

    /**
     * Waits for the next Copilot Free activation status of the watch. Returns no status when the watch closes.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchNextActivationStatusResult> nextActivationStatus(SessionModelListWatchNextActivationStatusParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.listWatch.nextActivationStatus", _p, ModelListWatchNextActivationStatusResult.class);
    }

    /**
     * Closes the watch, stops its background retries and activation, and releases its pending waits. Rejects a watch that is unknown, closed, or opened by another session or connection.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> close(SessionModelListWatchCloseParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.model.listWatch.close", _p, Void.class);
    }

}

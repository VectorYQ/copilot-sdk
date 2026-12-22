/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code nextActionPrediction} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionNextActionPredictionApi {

    private static final com.fasterxml.jackson.databind.ObjectMapper MAPPER = RpcMapper.INSTANCE;

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionNextActionPredictionApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reports what the user did with a Next Action Prediction suggestion.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reportInteraction(SessionNextActionPredictionReportInteractionParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.nextActionPrediction.reportInteraction", _p, Void.class);
    }

    /**
     * Reports the state of this connection's chat composer or a question's answer box, so the runtime doesn't steer over a user who is typing.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> updateInput(SessionNextActionPredictionUpdateInputParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.nextActionPrediction.updateInput", _p, Void.class);
    }

    /**
     * Asks for a Next Action Prediction suggestion now: a reply while the agent waits, a steer while it works, or the rest of what the user is typing. Report the input with `updateInput` first. Waits for the prediction, whose suggestion is also published in `next_action_prediction.changed`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionNextActionPredictionSuggestResult> suggest() {
        return caller.invoke("session.nextActionPrediction.suggest", java.util.Map.of("sessionId", this.sessionId), SessionNextActionPredictionSuggestResult.class);
    }

    /**
     * Replaces the host client's typed external-session context for this session's Next Action Prediction. The data stays in memory until replaced or the session ends.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reportSessions(SessionNextActionPredictionReportSessionsParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.nextActionPrediction.reportSessions", _p, Void.class);
    }

}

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
 * API methods for the {@code ui} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionUiApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionUiApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reads transient prompts and native service state for an attached conversation view.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiSnapshotResult> snapshot() {
        return caller.invoke("session.ui.snapshot", java.util.Map.of("sessionId", this.sessionId), SessionUiSnapshotResult.class);
    }

    /**
     * Runs a transient no-tools model query against the current conversation context.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiEphemeralQueryResult> ephemeralQuery(SessionUiEphemeralQueryParams params) {
        return caller.invoke("session.ui.ephemeralQuery", RpcMapper.sessionParams(params, this.sessionId), SessionUiEphemeralQueryResult.class);
    }

    /**
     * Requests structured input from a UI-capable client.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiElicitationResult> elicitation(SessionUiElicitationParams params) {
        return caller.invoke("session.ui.elicitation", RpcMapper.sessionParams(params, this.sessionId), SessionUiElicitationResult.class);
    }

    /**
     * Provides the user response for a pending elicitation request.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiHandlePendingElicitationResult> handlePendingElicitation(SessionUiHandlePendingElicitationParams params) {
        return caller.invoke("session.ui.handlePendingElicitation", RpcMapper.sessionParams(params, this.sessionId), SessionUiHandlePendingElicitationResult.class);
    }

    /**
     * Records one positive or negative rating for a live Fusion feedback request in this session. Optional nonempty written detail is accepted only with a negative rating. Unknown, invalid, cross-session, and duplicate submissions return RPC errors. Returns null on success.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> handlePendingFusionFeedback(SessionUiHandlePendingFusionFeedbackParams params) {
        return caller.invoke("session.ui.handlePendingFusionFeedback", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Adds nonempty written detail once to an already accepted negative Fusion rating in this session. Unknown, invalid, cross-session, premature, and duplicate submissions return RPC errors. Returns null on success.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> submitFusionFeedbackDetail(SessionUiSubmitFusionFeedbackDetailParams params) {
        return caller.invoke("session.ui.submitFusionFeedbackDetail", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Resolves a pending elicitation request after direct interaction in the trusted in-process client or authenticated owning host. Only a response to the built-in ask_user tool becomes trusted human evidence; a decline or dismissal records the person's refusal, which grants nothing.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UIElicitationResult> handleHumanAskUser(SessionUiHandleHumanAskUserParams params) {
        return caller.invoke("session.ui.handleHumanAskUser", RpcMapper.sessionParams(params, this.sessionId), UIElicitationResult.class);
    }

    /**
     * Resolves a pending `user_input.requested` event with the user's response.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiHandlePendingUserInputResult> handlePendingUserInput(SessionUiHandlePendingUserInputParams params) {
        return caller.invoke("session.ui.handlePendingUserInput", RpcMapper.sessionParams(params, this.sessionId), SessionUiHandlePendingUserInputResult.class);
    }

    /**
     * Resolves a pending `user_input.requested` event after direct interaction in the trusted in-process client or authenticated owning host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UIHandlePendingResult> handleHumanUserInput(SessionUiHandleHumanUserInputParams params) {
        return caller.invoke("session.ui.handleHumanUserInput", RpcMapper.sessionParams(params, this.sessionId), UIHandlePendingResult.class);
    }

    /**
     * Resolves a pending `sampling.requested` event with a sampling result, or rejects it.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiHandlePendingSamplingResult> handlePendingSampling(SessionUiHandlePendingSamplingParams params) {
        return caller.invoke("session.ui.handlePendingSampling", RpcMapper.sessionParams(params, this.sessionId), SessionUiHandlePendingSamplingResult.class);
    }

    /**
     * Resolves a pending `auto_mode_switch.requested` event with the user's accept/decline decision.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiHandlePendingAutoModeSwitchResult> handlePendingAutoModeSwitch(SessionUiHandlePendingAutoModeSwitchParams params) {
        return caller.invoke("session.ui.handlePendingAutoModeSwitch", RpcMapper.sessionParams(params, this.sessionId), SessionUiHandlePendingAutoModeSwitchResult.class);
    }

    /**
     * Resolves a pending `session_limits_exhausted.requested` event with the user's selected limit action.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiHandlePendingSessionLimitsExhaustedResult> handlePendingSessionLimitsExhausted(SessionUiHandlePendingSessionLimitsExhaustedParams params) {
        return caller.invoke("session.ui.handlePendingSessionLimitsExhausted", RpcMapper.sessionParams(params, this.sessionId), SessionUiHandlePendingSessionLimitsExhaustedResult.class);
    }

    /**
     * Resolves a pending `exit_plan_mode.requested` event with the user's response.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiHandlePendingExitPlanModeResult> handlePendingExitPlanMode(SessionUiHandlePendingExitPlanModeParams params) {
        return caller.invoke("session.ui.handlePendingExitPlanMode", RpcMapper.sessionParams(params, this.sessionId), SessionUiHandlePendingExitPlanModeResult.class);
    }

    /**
     * Resolves a pending `exit_plan_mode.requested` event after direct interaction in the trusted in-process client or authenticated owning host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UIHandlePendingResult> handleHumanExitPlanMode(SessionUiHandleHumanExitPlanModeParams params) {
        return caller.invoke("session.ui.handleHumanExitPlanMode", RpcMapper.sessionParams(params, this.sessionId), UIHandlePendingResult.class);
    }

    /**
     * Registers an in-process handler for auto-mode-switch requests so the server bridge skips dispatch. Set `autoModeRecovery` to also handle Auto recovery consent offers.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiRegisterDirectAutoModeSwitchHandlerResult> registerDirectAutoModeSwitchHandler() {
        return registerDirectAutoModeSwitchHandler(null);
    }

    /**
     * Registers an in-process handler for auto-mode-switch requests so the server bridge skips dispatch. Set `autoModeRecovery` to also handle Auto recovery consent offers.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiRegisterDirectAutoModeSwitchHandlerResult> registerDirectAutoModeSwitchHandler(SessionUiRegisterDirectAutoModeSwitchHandlerParams params) {
        return caller.invoke("session.ui.registerDirectAutoModeSwitchHandler", RpcMapper.optionalSessionParams(params, this.sessionId), SessionUiRegisterDirectAutoModeSwitchHandlerResult.class);
    }

    /**
     * Registers an in-process handler for auto-mode-switch requests so the server bridge skips dispatch. Set `autoModeRecovery` to also handle Auto recovery consent offers.
     *
     * @param autoModeRecovery whether to also handle Auto recovery consent offers
     * @return a future with the registration handle and recovery acknowledgment
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiRegisterDirectAutoModeSwitchHandlerResult> registerDirectAutoModeSwitchHandler(boolean autoModeRecovery) {
        return registerDirectAutoModeSwitchHandler(SessionUiRegisterDirectAutoModeSwitchHandlerParams.builder().sessionId(this.sessionId).autoModeRecovery(autoModeRecovery).build());
    }

    /**
     * Unregisters a previously-registered in-process auto-mode-switch handler by its opaque handle.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionUiUnregisterDirectAutoModeSwitchHandlerResult> unregisterDirectAutoModeSwitchHandler(SessionUiUnregisterDirectAutoModeSwitchHandlerParams params) {
        return caller.invoke("session.ui.unregisterDirectAutoModeSwitchHandler", RpcMapper.sessionParams(params, this.sessionId), SessionUiUnregisterDirectAutoModeSwitchHandlerResult.class);
    }

}

/**
 * Pending elicitation request ID and the user's response (accept/decline/cancel + form values).
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionUiHandleHumanAskUserParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The unique request ID from the elicitation.requested event */
    @JsonProperty("requestId") String requestId,
    /** The elicitation response (accept with form values, decline, or cancel) */
    @JsonProperty("result") UIElicitationResponse result,
    /** Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers. */
    @JsonProperty("decisionContext") PermissionDecisionContext decisionContext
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
        private String requestId;
        private UIElicitationResponse result;
        private PermissionDecisionContext decisionContext;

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
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder result(UIElicitationResponse value) {
            this.result = value;
            return this;
        }

        /**
         * Sets the {@code decisionContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder decisionContext(PermissionDecisionContext value) {
            this.decisionContext = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionUiHandleHumanAskUserParams build() {
            return new SessionUiHandleHumanAskUserParams(sessionId, WireJson.required(requestId, "requestId"), WireJson.required(result, "result"), decisionContext);
        }
    }
}

/**
 * Request ID of a pending `exit_plan_mode.requested` event and the user's response.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionUiHandleHumanExitPlanModeParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The unique request ID from the exit_plan_mode.requested event */
    @JsonProperty("requestId") String requestId,
    /** User response for a pending exit-plan-mode request, with approval state, selected action, auto-approve flag, and feedback. */
    @JsonProperty("response") UIExitPlanModeResponse response,
    /** Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers. */
    @JsonProperty("decisionContext") PermissionDecisionContext decisionContext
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
        private String requestId;
        private UIExitPlanModeResponse response;
        private PermissionDecisionContext decisionContext;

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
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code response} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder response(UIExitPlanModeResponse value) {
            this.response = value;
            return this;
        }

        /**
         * Sets the {@code decisionContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder decisionContext(PermissionDecisionContext value) {
            this.decisionContext = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionUiHandleHumanExitPlanModeParams build() {
            return new SessionUiHandleHumanExitPlanModeParams(sessionId, WireJson.required(requestId, "requestId"), WireJson.required(response, "response"), decisionContext);
        }
    }
}

/**
 * Request ID of a pending `user_input.requested` event and the user's response.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionUiHandleHumanUserInputParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The unique request ID from the user_input.requested event */
    @JsonProperty("requestId") String requestId,
    /** User response for a pending user-input request, with answer text and whether it was typed freeform. */
    @JsonProperty("response") UIUserInputResponse response,
    /** Who answered and how. When it says a person answered interactively (`source` `human_response` with `responseCapability` `interactive`), the runtime records the answer as the person's own authority for Assisted Permissions, but only from the session's authenticated owning connection or the in-process host; an answer from any other caller settles without it. The runtime decides which answers carry authority. Omit for automated answers. */
    @JsonProperty("decisionContext") PermissionDecisionContext decisionContext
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
        private String requestId;
        private UIUserInputResponse response;
        private PermissionDecisionContext decisionContext;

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
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code response} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder response(UIUserInputResponse value) {
            this.response = value;
            return this;
        }

        /**
         * Sets the {@code decisionContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder decisionContext(PermissionDecisionContext value) {
            this.decisionContext = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionUiHandleHumanUserInputParams build() {
            return new SessionUiHandleHumanUserInputParams(sessionId, WireJson.required(requestId, "requestId"), WireJson.required(response, "response"), decisionContext);
        }
    }
}

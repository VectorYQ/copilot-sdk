/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code feedback.upload} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerFeedbackUploadApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerFeedbackUploadApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Starts the single saved desktop archive upload authorized at native host launch after fresh affirmative consent. Only its launch-bound owner may call this method; no file path, token, or destination is accepted over RPC.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadSnapshot> start(FeedbackUploadStartParams params) {
        return caller.invoke("feedback.upload.start", params, FeedbackUploadSnapshot.class);
    }

    /**
     * Resolves the feedback upload destination from this connection's credential environment without a network request. Returns the validated service origin, or fixed safe text when the configured destination is invalid.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadConfigurationResult> getConfiguration() {
        return caller.invoke("feedback.upload.getConfiguration", java.util.Map.of(), FeedbackUploadConfigurationResult.class);
    }

    /**
     * Starts uploading one saved CLI feedback archive after fresh affirmative consent. Resolves the selected GitHub.com account through this connection's original account owner once, before the first request; the token never crosses the wire. The calling connection owns the upload; connection teardown cancels it. Read and cancel it with feedback.upload.read and feedback.upload.cancel.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadSnapshot> startForAccount(FeedbackUploadStartForAccountParams params) {
        return caller.invoke("feedback.upload.startForAccount", params, FeedbackUploadSnapshot.class);
    }

    /**
     * Reads local progress of a launch-bound or account upload owned by this connection, optionally waiting for a changed revision. Terminal outcomes return immediately. Canceling a read does not cancel the upload.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadSnapshot> read(FeedbackUploadReadParams params) {
        return caller.invoke("feedback.upload.read", params, FeedbackUploadSnapshot.class);
    }

    /**
     * Requests cancellation of a launch-bound or account upload owned by this connection. Local archive remains available; remote cancellation is best effort, not erasure.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadCancelResult> cancel(FeedbackUploadCancelParams params) {
        return caller.invoke("feedback.upload.cancel", params, FeedbackUploadCancelResult.class);
    }

}

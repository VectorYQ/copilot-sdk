/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code account.authenticate} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerAccountAuthenticateApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAccountAuthenticateApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Creates a connection-owned flow to authenticate and save one provider account. Does not contact the provider or select an account.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AccountAuthenticateBeginResult> begin(AccountAuthenticateBeginParams params) {
        return caller.invoke("account.authenticate.begin", params, AccountAuthenticateBeginResult.class);
    }

    /**
     * Advances authentication through the original owner. A completed flow saves the account without activating it or setting a default.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AccountAuthenticateStep> advance(AccountAuthenticateAdvanceParams params) {
        return caller.invoke("account.authenticate.advance", params, AccountAuthenticateStep.class);
    }

    /**
     * Cancels a flow owned by this connection. Does not undo an already saved account.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> cancel(AccountAuthenticateCancelParams params) {
        return caller.invoke("account.authenticate.cancel", params, Void.class);
    }

}

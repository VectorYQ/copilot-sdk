/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code account.webReauthorize} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerAccountWebReauthorizeApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAccountWebReauthorizeApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Starts a browser reauthorization of one saved GitHub.com OAuth account through the original account owner, without creating a session. Returns the authorize URL with the account login as a hint; the runtime rejects a credential for another account before persistence. The calling connection owns the flow; connection teardown cancels it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthLoginBegun> begin(AccountWebReauthorizeBeginParams params) {
        return caller.invoke("account.webReauthorize.begin", params, AuthLoginBegun.class);
    }

    /**
     * Awaits the browser callback and token exchange, or answers a previous plaintext-storage request. Never saves plaintext without a later explicit decision. Rejects another connection's flow, a flow created by account.authenticate, and a changed original account owner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthLoginStep> advance(AccountWebReauthorizeAdvanceParams params) {
        return caller.invoke("account.webReauthorize.advance", params, AuthLoginStep.class);
    }

    /**
     * Opens the authorize URL for a browser reauthorization flow owned by this connection.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> openBrowser(AccountWebReauthorizeOpenBrowserParams params) {
        return caller.invoke("account.webReauthorize.openBrowser", params, Void.class);
    }

    /**
     * Cancels this connection's browser reauthorization flow, stops its loopback listener, and discards any pending plaintext-storage decision.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> cancel(AccountWebReauthorizeCancelParams params) {
        return caller.invoke("account.webReauthorize.cancel", params, Void.class);
    }

}

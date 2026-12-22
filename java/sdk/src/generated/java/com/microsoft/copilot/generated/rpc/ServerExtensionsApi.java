/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code extensions} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerExtensionsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerExtensionsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Signals extension children across every session and engine before process exit. Requires a trusted in-process CLI host. Latches shutdown so concurrent hosts inherit the signal, without closing sessions or their protocol peers. Each host retains its normal ordered teardown. Returns the number of signaled hosts; registry failures are logged.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Long> beginProcessShutdown() {
        return caller.invoke("extensions.beginProcessShutdown", java.util.Map.of(), Long.class);
    }

    /**
     * Discovers user and enabled installed-plugin extensions from persisted Copilot home state, including enablement preferences. Launch-scoped additional plugins are not included.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ExtensionsDiscoverResult> discover() {
        return caller.invoke("extensions.discover", java.util.Map.of(), ExtensionsDiscoverResult.class);
    }

    /**
     * Persistently enables extension IDs for future sessions. Active sessions are unchanged; use session.extensions.enable to update them.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(ExtensionsEnableParams params) {
        return caller.invoke("extensions.enable", params, Void.class);
    }

    /**
     * Persistently disables extension IDs for future sessions. Active sessions are unchanged; use session.extensions.disable to update them.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(ExtensionsDisableParams params) {
        return caller.invoke("extensions.disable", params, Void.class);
    }

}

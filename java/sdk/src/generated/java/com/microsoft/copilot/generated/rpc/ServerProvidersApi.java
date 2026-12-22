/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code providers} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerProvidersApi {

    private final RpcCaller caller;

    /** API methods for the {@code providers.config} sub-namespace. */
    public final ServerProvidersConfigApi config;

    /** @param caller the RPC transport function */
    ServerProvidersApi(RpcCaller caller) {
        this.caller = caller;
        this.config = new ServerProvidersConfigApi(caller);
    }

    /**
     * Resolves the host provider context and its diagnostics before creating a session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ProviderContextResolveResult> resolveContext(ProvidersResolveContextParams params) {
        return caller.invoke("providers.resolveContext", params, ProviderContextResolveResult.class);
    }

}

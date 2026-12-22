/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code host.events} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerHostEventsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerHostEventsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Resolves after the runtime sends this connection every host.event notification emitted before the request, so a client that reads notifications in order has received them first. Session-scoped events held behind a pending create or resume response stay held. Marked internal because it exists to carry the CLI host-event barrier off the napi boundary.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> flush() {
        return caller.invoke("host.events.flush", java.util.Map.of(), Void.class);
    }

}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;
import javax.annotation.processing.Generated;

/**
 * API methods for the {@code remote} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerRemoteApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerRemoteApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Reads the Mission Control task URL that this host registered for a session, or null without a registration.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteGetFrontendUrlResult> getRegisteredFrontendUrl(RemoteGetRegisteredFrontendUrlParams params) {
        return caller.invoke("remote.getRegisteredFrontendUrl", params, RemoteGetFrontendUrlResult.class);
    }

}

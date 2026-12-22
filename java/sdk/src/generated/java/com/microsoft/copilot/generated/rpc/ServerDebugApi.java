/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code debug} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerDebugApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerDebugApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Collects explicitly selected host diagnostics without a live session. Session identity is archive metadata only. Redacts against live process registrations and sensitive values selected from caller and child environment snapshots for this collection only. Extensions cannot call this method. IDE and SDK hosts can archive pre-collected diagnostics before session startup.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionDebugCollectLogsResult> collectLogsForHost(DebugCollectLogsForHostParams params) {
        return caller.invoke("debug.collectLogsForHost", params, SessionDebugCollectLogsResult.class);
    }

}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code capabilities} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionCapabilitiesApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionCapabilitiesApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reads the session capabilities that this runtime's own session representation currently has, in the `SessionCapabilities` shape. Includes host-owned capabilities, direct capability updates, and attached providers without registering a provider. For a remote session, reports this runtime's local capabilities, not the remote execution host's capabilities. Omits connection-scoped `autoModeRecovery`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<LocalSessionCapabilities> getLocal() {
        return caller.invoke("session.capabilities.getLocal", java.util.Map.of("sessionId", this.sessionId), LocalSessionCapabilities.class);
    }

}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.Objects;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code plugins.builtin} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerPluginsBuiltinApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerPluginsBuiltinApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Replaces this server's trusted built-in plugin directories while no sessions are active.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> set(PluginsBuiltinSetParams params) {
        return caller.invoke("plugins.builtin.set", params, Void.class);
    }

    /**
     * Replaces this server's trusted built-in plugin directories while no sessions are active.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> set(PluginsBuiltinSetRequest request) {
        return caller.invoke("plugins.builtin.set", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Discovers bundled plugins through the installed distribution resolver and authoritative manifest scanner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PluginBuiltinDiscoverResult> discover(PluginsBuiltinDiscoverParams params) {
        return caller.invoke("plugins.builtin.discover", params, PluginBuiltinDiscoverResult.class);
    }

    /**
     * Resolves bundled Browser activation from managed-over-user whole-plugin policy through this connection's original credential owner. Preserves policy-helper and forced-refresh failures and the existing two-second inspection budget.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PluginsBuiltinResolveActivationResult> resolveActivation(PluginsBuiltinResolveActivationParams params) {
        return caller.invoke("plugins.builtin.resolveActivation", params, PluginsBuiltinResolveActivationResult.class);
    }

}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code account.authProvider} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerAccountAuthProviderApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAccountAuthProviderApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Lists authentication providers and whether the calling connection supports signing in with each. Unavailable providers remain in the list.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<List<AuthProviderDescriptor>> list() {
        return caller.invoke("account.authProvider.list", java.util.Map.of(), RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, AuthProviderDescriptor.class));
    }

}

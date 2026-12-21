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
 * API methods for the {@code models} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerModelsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerModelsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Lists Copilot models available to the authenticated user.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ModelsListResult> list() {
        return list(null);
    }

    /**
     * Lists Copilot models available to the authenticated user.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ModelsListResult> list(ModelsListParams params) {
        return caller.invoke("models.list", params == null ? java.util.Map.of() : params, ModelsListResult.class);
    }

    /**
     * Resolves a trusted host's captured selection using its local provider context without changing a session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelResolveSelectionResult> resolveSelection(ModelsResolveSelectionParams params) {
        return caller.invoke("models.resolveSelection", params, ModelResolveSelectionResult.class);
    }

    /**
     * Returns the running runtime's complete catalog of well-known built-in model IDs without authentication or network access.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ModelsGetBuiltInCatalogResult> getBuiltInCatalog() {
        return caller.invoke("models.getBuiltInCatalog", java.util.Map.of(), ModelsGetBuiltInCatalogResult.class);
    }

    /**
     * Resolves the model, Auto routing profile, reasoning effort, and context tier a host's first session starts with, from the command-line, settings, and environment sources the host gathered. Command-line values win over settings, and settings win over the environment. Rejects a command-line Auto routing profile with a concrete model, an unknown profile, or a command-line profile the host cannot route on. An ambient profile the host cannot route on is ignored and reported in `autoTierFallbackNotice`. Needs no session, credentials, or network access.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelsResolveStartupConfigurationResult> resolveStartupConfiguration(ModelsResolveStartupConfigurationParams params) {
        return caller.invoke("models.resolveStartupConfiguration", params, ModelsResolveStartupConfigurationResult.class);
    }

    /**
     * Validates the model, reasoning effort, and plan-mode selection a trusted in-process CLI host gathered for a non-interactive session before its first turn. Reads the calling host's state for `sessionId`, claims an explicit command-line reasoning effort, and records the plan-mode Auto fallback.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelsResolveHeadlessConfigurationResult> resolveHeadlessConfiguration(ModelsResolveHeadlessConfigurationParams params) {
        return caller.invoke("models.resolveHeadlessConfiguration", params, ModelsResolveHeadlessConfigurationResult.class);
    }

    /**
     * Reports the unit of each model's published token prices: AI Credits or nano-AIU. Pair these units with models.list prices by model ID and use identical account-selection options for both calls. When options are omitted, the current account and its model providers are used.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ModelsListTokenPriceUnitsResult> listTokenPriceUnits() {
        return listTokenPriceUnits(null);
    }

    /**
     * Reports the unit of each model's published token prices: AI Credits or nano-AIU. Pair these units with models.list prices by model ID and use identical account-selection options for both calls. When options are omitted, the current account and its model providers are used.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ModelsListTokenPriceUnitsResult> listTokenPriceUnits(ModelsListTokenPriceUnitsParams params) {
        return caller.invoke("models.listTokenPriceUnits", params == null ? java.util.Map.of() : params, ModelsListTokenPriceUnitsResult.class);
    }

    /**
     * Resolves the default model from the calling host's settings, without the managed model of any session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelResolveDefaultResult> resolveDefault(ModelsResolveDefaultParams params) {
        return caller.invoke("models.resolveDefault", params, ModelResolveDefaultResult.class);
    }

    /**
     * Reads Auto picker availability from the controller's local session snapshot.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> hostAutoAvailability(ModelsHostAutoAvailabilityParams params) {
        return caller.invoke("models.hostAutoAvailability", params, Boolean.class);
    }

}

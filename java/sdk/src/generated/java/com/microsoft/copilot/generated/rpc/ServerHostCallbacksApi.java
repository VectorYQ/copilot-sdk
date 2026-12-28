/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code host.callbacks} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerHostCallbacksApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerHostCallbacksApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Registers narrow foreground and controller-local spawn callbacks on the original SDK-owned runtime connection. Other connections cannot register them. Replaces this owner's previous registration and cancels its pending callbacks. Omitted flags disable their callback; disabling both clears the registration. The runtime keeps canonical session ownership.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> register(HostCallbacksRegisterParams params) {
        return caller.invoke("host.callbacks.register", params, Void.class);
    }

    /**
     * Updates application callback capabilities only on the original SDK runtime controller. Omitted flags preserve their current values; false disables the selected callback. This registration does not change foreground or spawn callbacks. The runtime retains session and process ownership.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> registerApplication(HostCallbacksRegisterApplicationParams params) {
        return caller.invoke("host.callbacks.registerApplication", params, Void.class);
    }

}

/**
 * Application callbacks from the original SDK-owned runtime controller.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostCallbacksRegisterApplicationParams(
    /** Forward host-driven MCP OAuth store, progress, and authorization requests to this application. */
    @JsonProperty("mcpOauth") Boolean mcpOauth,
    /** Ask the application to release session-local resources during canonical shutdown. */
    @JsonProperty("sessionDisposal") Boolean sessionDisposal,
    /** Allow memory snapshot requests to the original application. */
    @JsonProperty("memorySnapshots") Boolean memorySnapshots,
    /** Ask the original application to finish its cleanup and final telemetry before runtime shutdown. */
    @JsonProperty("shutdown") Boolean shutdown,
    /** Notify the original application when extension negotiation or configuration settles. */
    @JsonProperty("extensionHostStateChanged") Boolean extensionHostStateChanged,
    /** Ask the original application for its CLI documentation help. */
    @JsonProperty("cliDocumentationHelp") Boolean cliDocumentationHelp
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private Boolean mcpOauth;
        private Boolean sessionDisposal;
        private Boolean memorySnapshots;
        private Boolean shutdown;
        private Boolean extensionHostStateChanged;
        private Boolean cliDocumentationHelp;

        /**
         * Sets the {@code mcpOauth} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcpOauth(Boolean value) {
            this.mcpOauth = value;
            return this;
        }

        /**
         * Sets the {@code sessionDisposal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionDisposal(Boolean value) {
            this.sessionDisposal = value;
            return this;
        }

        /**
         * Sets the {@code memorySnapshots} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder memorySnapshots(Boolean value) {
            this.memorySnapshots = value;
            return this;
        }

        /**
         * Sets the {@code shutdown} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder shutdown(Boolean value) {
            this.shutdown = value;
            return this;
        }

        /**
         * Sets the {@code extensionHostStateChanged} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder extensionHostStateChanged(Boolean value) {
            this.extensionHostStateChanged = value;
            return this;
        }

        /**
         * Sets the {@code cliDocumentationHelp} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliDocumentationHelp(Boolean value) {
            this.cliDocumentationHelp = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostCallbacksRegisterApplicationParams build() {
            return new HostCallbacksRegisterApplicationParams(mcpOauth, sessionDisposal, memorySnapshots, shutdown, extensionHostStateChanged, cliDocumentationHelp);
        }
    }
}

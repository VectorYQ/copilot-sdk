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

/**
 * Reads the task link this host registered for a session it does not own.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteGetRegisteredFrontendUrlParams(
    /** Public identity of the session that the task link was registered for. */
    @JsonProperty("publicSessionId") String publicSessionId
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
        private String publicSessionId;

        /**
         * Sets the {@code publicSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder publicSessionId(String value) {
            this.publicSessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteGetRegisteredFrontendUrlParams build() {
            return new RemoteGetRegisteredFrontendUrlParams(WireJson.required(publicSessionId, "publicSessionId"));
        }
    }
}

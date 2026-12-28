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
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code permissions.locations} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerPermissionsLocationsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerPermissionsLocationsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Drops stored per-location permission grants whose directory no longer exists, and reports which location keys were removed. Runs against the permission store under the runtime's own Copilot home, the same store `session.permissions.locations.resolve` reads. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on. It can become public once an SDK consumer needs to prune its own permission store.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<LocationPermissionsCleanupResult> cleanupOrphaned() {
        return caller.invoke("permissions.locations.cleanupOrphaned", java.util.Map.of(), LocationPermissionsCleanupResult.class);
    }

}

/**
 * Which stored location permissions were dropped because their directory is gone.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LocationPermissionsCleanupResult(
    /** Location keys whose grants were removed. Empty when every stored location still exists. */
    @JsonProperty("removedLocationKeys") List<String> removedLocationKeys
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    public static final class Builder {
        private Builder() {}
        private List<String> removedLocationKeys;

        /**
         * Sets the {@code removedLocationKeys} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder removedLocationKeys(List<String> value) {
            this.removedLocationKeys = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocationPermissionsCleanupResult build() {
            return new LocationPermissionsCleanupResult(WireJson.required(removedLocationKeys, "removedLocationKeys"));
        }
    }
}

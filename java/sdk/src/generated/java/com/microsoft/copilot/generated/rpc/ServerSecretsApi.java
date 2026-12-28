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
 * API methods for the {@code secrets} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerSecretsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerSecretsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Redacts host output with the runtime's current secret sources, including when SDK-managed secret registration is disabled. Extensions cannot call this method. Does not retain the input.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SecretsFilterResult> filterForHost(SecretsFilterForHostParams params) {
        return caller.invoke("secrets.filterForHost", params, SecretsFilterResult.class);
    }

    /**
     * Registers secret values for best-effort redaction in session logs and exports while this client remains connected. Repeated adds are idempotent. Discouraged for runtime code: retain an owned secret registration instead. Remove rotating or unused values with secrets.removeFilterValues; historical output and late echoes may no longer be redacted after removal or disconnect.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SecretsAddFilterValuesResult> addFilterValues(SecretsAddFilterValuesParams params) {
        return caller.invoke("secrets.addFilterValues", params, SecretsAddFilterValuesResult.class);
    }

    /**
     * Releases values previously added by this client. Repeated or unmatched removals are no-ops; other live registrations remain effective. Only remove values once they are reasonably unlikely to be logged again: historical output and late echoes may no longer be redacted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SecretsRemoveFilterValuesResult> removeFilterValues(SecretsRemoveFilterValuesParams params) {
        return caller.invoke("secrets.removeFilterValues", params, SecretsRemoveFilterValuesResult.class);
    }

    /**
     * Redacts text or JSON with the runtime's process filter, including registered values and live environment sources. Requires COPILOT_ENABLE_SECRET_FILTERING=true in the runtime's environment, as for secrets.addFilterValues.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SecretsFilterResult> filter(SecretsFilterParams params) {
        return caller.invoke("secrets.filter", params, SecretsFilterResult.class);
    }

}

/**
 * Content to redact with the runtime's process filter.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SecretsFilterForHostParams(
    /** Content to redact. The runtime never returns its registered secret values. */
    @JsonProperty("text") String text,
    /** Content representation. Defaults to plain text. */
    @JsonProperty("format") SecretFilterFormat format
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
        private String text;
        private SecretFilterFormat format;

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            return this;
        }

        /**
         * Sets the {@code format} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder format(SecretFilterFormat value) {
            this.format = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SecretsFilterForHostParams build() {
            return new SecretsFilterForHostParams(WireJson.required(text, "text"), format);
        }
    }
}

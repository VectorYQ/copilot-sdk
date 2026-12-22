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

/**
 * A public sealing key in the host endpoint-record shape; never contains private key material.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record HostSealingKey(
    /** Backend-generated identifier selecting the recipient key. */
    @JsonProperty("keyId") String keyId,
    /** Trust domain served by this key, such as auth-token or mcp-auth-token. */
    @JsonProperty("use") String use,
    /** Backend-supported sealing algorithm. */
    @JsonProperty("algorithm") String algorithm,
    /** Standard base64-encoded public recipient key. */
    @JsonProperty("publicKey") String publicKey
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public HostSealingKey {}

    /**
     * Returns a named builder.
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
        private String keyId;
        private String use;
        private String algorithm;
        private String publicKey;

        /**
         * Sets the {@code keyId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder keyId(String value) {
            this.keyId = value;
            return this;
        }

        /**
         * Sets the {@code use} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder use(String value) {
            this.use = value;
            return this;
        }

        /**
         * Sets the {@code algorithm} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder algorithm(String value) {
            this.algorithm = value;
            return this;
        }

        /**
         * Sets the {@code publicKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder publicKey(String value) {
            this.publicKey = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostSealingKey build() {
            if (keyId == null) throw new IllegalStateException("Missing required property: keyId");
            if (use == null) throw new IllegalStateException("Missing required property: use");
            if (algorithm == null) throw new IllegalStateException("Missing required property: algorithm");
            if (publicKey == null) throw new IllegalStateException("Missing required property: publicKey");
            return new HostSealingKey(keyId, use, algorithm, publicKey);
        }
    }
}

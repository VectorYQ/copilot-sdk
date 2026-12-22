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

/**
 * Public metadata from a live host; obtaining it does not authorize a connection.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record HostPublicIdentity(
    /** Stable compute identity selecting the host's catalog within its runtime data directory. */
    @JsonProperty("computeId") String computeId,
    /** Runtime-generated listener UUID, fresh on every start even when the caller reuses hostId; not a compute identity. */
    @JsonProperty("generation") String generation,
    /** Actual bound WebSocket endpoint, without connection credentials. */
    @JsonProperty("address") String address,
    /** Current backend sealing keys. An empty set means sealing is unavailable. */
    @JsonProperty("encryptionKeys") List<HostSealingKey> encryptionKeys
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public HostPublicIdentity {}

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
        private String computeId;
        private String generation;
        private String address;
        private List<HostSealingKey> encryptionKeys;

        /**
         * Sets the {@code computeId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder computeId(String value) {
            this.computeId = value;
            return this;
        }

        /**
         * Sets the {@code generation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generation(String value) {
            this.generation = value;
            return this;
        }

        /**
         * Sets the {@code address} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder address(String value) {
            this.address = value;
            return this;
        }

        /**
         * Sets the {@code encryptionKeys} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder encryptionKeys(List<HostSealingKey> value) {
            this.encryptionKeys = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostPublicIdentity build() {
            if (computeId == null) throw new IllegalStateException("Missing required property: computeId");
            if (generation == null) throw new IllegalStateException("Missing required property: generation");
            if (address == null) throw new IllegalStateException("Missing required property: address");
            if (encryptionKeys == null) throw new IllegalStateException("Missing required property: encryptionKeys");
            return new HostPublicIdentity(computeId, generation, address, encryptionKeys);
        }
    }
}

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
 * A cleanup failure whose attribution the runtime verifies before publication.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostSessionCleanupFailure(
    /** Native resource of the application facade. */
    @JsonProperty("nativeSessionId") String nativeSessionId,
    /** Original application binding token. */
    @JsonProperty("registrationToken") String registrationToken,
    /** Original native resource generation. */
    @JsonProperty("generation") String generation,
    /** Rendered application error. */
    @JsonProperty("failure") Object failure
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostSessionCleanupFailure {}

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
        private String nativeSessionId;
        private String registrationToken;
        private String generation;
        private Object failure;

        /**
         * Sets the {@code nativeSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder nativeSessionId(String value) {
            this.nativeSessionId = value;
            return this;
        }

        /**
         * Sets the {@code registrationToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder registrationToken(String value) {
            this.registrationToken = value;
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
         * Sets the {@code failure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder failure(Object value) {
            this.failure = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostSessionCleanupFailure build() {
            if (nativeSessionId == null) throw new IllegalStateException("Missing required property: nativeSessionId");
            if (registrationToken == null) throw new IllegalStateException("Missing required property: registrationToken");
            if (generation == null) throw new IllegalStateException("Missing required property: generation");
            if (failure == null) throw new IllegalStateException("Missing required property: failure");
            return new HostSessionCleanupFailure(nativeSessionId, registrationToken, generation, failure);
        }
    }
}

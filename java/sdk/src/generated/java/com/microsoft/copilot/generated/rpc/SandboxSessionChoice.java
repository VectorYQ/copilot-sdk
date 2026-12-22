/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Runtime owner and explicit choice that a conditional reset must still match.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxSessionChoice(
    /** Runtime incarnation of the session that accepted the settings edit. */
    @JsonProperty("incarnation") Long incarnation,
    /** Explicit choice revision from the accepted sandbox snapshot. */
    @JsonProperty("revision") Long revision
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxSessionChoice {}

    /**
     * Returns a named builder.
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
        private Long incarnation;
        private Long revision;

        /**
         * Sets the {@code incarnation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder incarnation(Long value) {
            this.incarnation = value;
            return this;
        }

        /**
         * Sets the {@code revision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder revision(Long value) {
            this.revision = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxSessionChoice build() {
            if (incarnation == null) throw new IllegalStateException("Missing required property: incarnation");
            if (revision == null) throw new IllegalStateException("Missing required property: revision");
            return new SandboxSessionChoice(incarnation, revision);
        }
    }
}

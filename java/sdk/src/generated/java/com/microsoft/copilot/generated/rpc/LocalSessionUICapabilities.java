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
 * UI capabilities of this runtime's session representation, named as in `SessionCapabilities.ui`.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LocalSessionUICapabilities(
    /** Whether a structured input responder is available. */
    @JsonProperty("elicitation") Boolean elicitation,
    /** Whether an interactive MCP Apps renderer is available. */
    @JsonProperty("mcpApps") Boolean mcpApps,
    /** Whether a canvas renderer is available. */
    @JsonProperty("canvases") Boolean canvases
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    LocalSessionUICapabilities {}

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
        private Boolean elicitation;
        private Boolean mcpApps;
        private Boolean canvases;

        /**
         * Sets the {@code elicitation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder elicitation(Boolean value) {
            this.elicitation = value;
            return this;
        }

        /**
         * Sets the {@code mcpApps} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpApps(Boolean value) {
            this.mcpApps = value;
            return this;
        }

        /**
         * Sets the {@code canvases} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder canvases(Boolean value) {
            this.canvases = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalSessionUICapabilities build() {
            if (elicitation == null) throw new IllegalStateException("Missing required property: elicitation");
            if (mcpApps == null) throw new IllegalStateException("Missing required property: mcpApps");
            if (canvases == null) throw new IllegalStateException("Missing required property: canvases");
            return new LocalSessionUICapabilities(elicitation, mcpApps, canvases);
        }
    }
}

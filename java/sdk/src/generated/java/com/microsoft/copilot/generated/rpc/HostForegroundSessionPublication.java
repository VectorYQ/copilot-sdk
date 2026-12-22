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
 * Runtime identity of one foreground publication.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostForegroundSessionPublication(
    /** Session displayed by this view. */
    @JsonProperty("sessionId") String sessionId,
    /** Identity of this publication, including repeated selection of the same session. */
    @JsonProperty("selectionId") Long selectionId,
    /** Canonical session incarnation admitted by this publication. */
    @JsonProperty("sessionGeneration") Long sessionGeneration
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostForegroundSessionPublication {}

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
        private String sessionId;
        private Long selectionId;
        private Long sessionGeneration;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code selectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder selectionId(Long value) {
            this.selectionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionGeneration} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionGeneration(Long value) {
            this.sessionGeneration = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostForegroundSessionPublication build() {
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            if (selectionId == null) throw new IllegalStateException("Missing required property: selectionId");
            if (sessionGeneration == null) throw new IllegalStateException("Missing required property: sessionGeneration");
            return new HostForegroundSessionPublication(sessionId, selectionId, sessionGeneration);
        }
    }
}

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
 * The foreground selection already made by the original runtime controller.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostSetForegroundSessionParams(
    /** Existing local session, or null to clear the foreground selection. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("sessionId") String sessionId,
    /** Return a new publication identity for conditional cleanup. Requires a non-null sessionId. Defaults to false. */
    @JsonProperty("returnPublication") Boolean returnPublication,
    /** Clear only this matching publication and session incarnation. Requires a null sessionId. */
    @JsonProperty("expectedPublication") HostForegroundSessionPublication expectedPublication
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostSetForegroundSessionParams {}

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
        private boolean $presence0;
        private Boolean returnPublication;
        private HostForegroundSessionPublication expectedPublication;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code returnPublication} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder returnPublication(Boolean value) {
            this.returnPublication = value;
            return this;
        }

        /**
         * Sets the {@code expectedPublication} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expectedPublication(HostForegroundSessionPublication value) {
            this.expectedPublication = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostSetForegroundSessionParams build() {
            if (!$presence0) throw new IllegalStateException("Missing required property: sessionId");
            return new HostSetForegroundSessionParams(sessionId, returnPublication, expectedPublication);
        }
    }
}

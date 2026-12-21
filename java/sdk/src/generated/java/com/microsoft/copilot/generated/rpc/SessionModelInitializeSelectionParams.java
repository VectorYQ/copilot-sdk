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
import javax.annotation.processing.Generated;

/**
 * Startup inputs that an interactive host applies once to its own session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelInitializeSelectionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Model requested on the command line or restored by the host. */
    @JsonProperty("cliModel") String cliModel,
    /** Reasoning effort requested on the command line. */
    @JsonProperty("cliReasoningEffort") String cliReasoningEffort,
    /** Context tier requested on the command line. */
    @JsonProperty("cliContextTier") String cliContextTier,
    /** Reasoning effort from host settings, used when the session has none. */
    @JsonProperty("fallbackReasoningEffort") String fallbackReasoningEffort,
    /** Context tier from host settings, used when the session has none. */
    @JsonProperty("fallbackContextTier") String fallbackContextTier,
    /** Whether the signed-in user has staff access. */
    @JsonProperty("stateStaff") Boolean stateStaff,
    /** Masks model names that the catalog marks as hidden in streamer mode. */
    @JsonProperty("streamerMode") Boolean streamerMode
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionModelInitializeSelectionParams {}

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
        private String cliModel;
        private String cliReasoningEffort;
        private String cliContextTier;
        private String fallbackReasoningEffort;
        private String fallbackContextTier;
        private Boolean stateStaff;
        private Boolean streamerMode;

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
         * Sets the {@code cliModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliModel(String value) {
            this.cliModel = value;
            return this;
        }

        /**
         * Sets the {@code cliReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliReasoningEffort(String value) {
            this.cliReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code cliContextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliContextTier(String value) {
            this.cliContextTier = value;
            return this;
        }

        /**
         * Sets the {@code fallbackReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fallbackReasoningEffort(String value) {
            this.fallbackReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code fallbackContextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fallbackContextTier(String value) {
            this.fallbackContextTier = value;
            return this;
        }

        /**
         * Sets the {@code stateStaff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder stateStaff(Boolean value) {
            this.stateStaff = value;
            return this;
        }

        /**
         * Sets the {@code streamerMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder streamerMode(Boolean value) {
            this.streamerMode = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelInitializeSelectionParams build() {
            return new SessionModelInitializeSelectionParams(sessionId, cliModel, cliReasoningEffort, cliContextTier, fallbackReasoningEffort, fallbackContextTier, stateStaff, streamerMode);
        }
    }
}

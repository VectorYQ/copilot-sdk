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
 * Resolved attribution and policy for an application-owned runtime.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostTelemetryOptions(
    /** First-party client type: cli-interactive, cli-prompt, cli-acp, or cli-server. */
    @JsonProperty("clientType") String clientType,
    /** Whether this application runs in server mode. */
    @JsonProperty("serverMode") Boolean serverMode,
    /** Whether a custom model provider disables first-party uploads. */
    @JsonProperty("hasCustomProvider") Boolean hasCustomProvider,
    /** Whether this application has staff configuration. */
    @JsonProperty("configStaff") Boolean configStaff,
    /** Whether streamer mode disables sensitive diagnostics. */
    @JsonProperty("streamerMode") Boolean streamerMode
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostTelemetryOptions {}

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
        private String clientType;
        private Boolean serverMode;
        private Boolean hasCustomProvider;
        private Boolean configStaff;
        private Boolean streamerMode;

        /**
         * Sets the {@code clientType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientType(String value) {
            this.clientType = value;
            return this;
        }

        /**
         * Sets the {@code serverMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverMode(Boolean value) {
            this.serverMode = value;
            return this;
        }

        /**
         * Sets the {@code hasCustomProvider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hasCustomProvider(Boolean value) {
            this.hasCustomProvider = value;
            return this;
        }

        /**
         * Sets the {@code configStaff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configStaff(Boolean value) {
            this.configStaff = value;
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
        public HostTelemetryOptions build() {
            if (clientType == null) throw new IllegalStateException("Missing required property: clientType");
            if (serverMode == null) throw new IllegalStateException("Missing required property: serverMode");
            if (hasCustomProvider == null) throw new IllegalStateException("Missing required property: hasCustomProvider");
            if (configStaff == null) throw new IllegalStateException("Missing required property: configStaff");
            if (streamerMode == null) throw new IllegalStateException("Missing required property: streamerMode");
            return new HostTelemetryOptions(clientType, serverMode, hasCustomProvider, configStaff, streamerMode);
        }
    }
}

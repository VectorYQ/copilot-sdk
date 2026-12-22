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
 * The final status of one Copilot Free activation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchActivationStatus(
    /** Status kind. */
    @JsonProperty("type") ModelListWatchActivationStatusType type,
    /** Milliseconds since the activation started. */
    @JsonProperty("durationMs") Long durationMs,
    /** Catalog attempts that the activation made. */
    @JsonProperty("attempts") Long attempts,
    /** First listed model on success. */
    @JsonProperty("modelId") String modelId,
    /** Copilot feature settings page on timeout. */
    @JsonProperty("settingsUrl") String settingsUrl
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelListWatchActivationStatus {}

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
        private ModelListWatchActivationStatusType type;
        private Long durationMs;
        private Long attempts;
        private String modelId;
        private String settingsUrl;

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(ModelListWatchActivationStatusType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code durationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder durationMs(Long value) {
            this.durationMs = value;
            return this;
        }

        /**
         * Sets the {@code attempts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder attempts(Long value) {
            this.attempts = value;
            return this;
        }

        /**
         * Sets the {@code modelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelId(String value) {
            this.modelId = value;
            return this;
        }

        /**
         * Sets the {@code settingsUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settingsUrl(String value) {
            this.settingsUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchActivationStatus build() {
            if (type == null) throw new IllegalStateException("Missing required property: type");
            if (durationMs == null) throw new IllegalStateException("Missing required property: durationMs");
            if (attempts == null) throw new IllegalStateException("Missing required property: attempts");
            return new ModelListWatchActivationStatus(type, durationMs, attempts, modelId, settingsUrl);
        }
    }
}

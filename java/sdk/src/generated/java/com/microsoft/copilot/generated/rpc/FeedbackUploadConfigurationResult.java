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
 * Feedback upload destination resolved from the connection's credential environment. Exactly one field is present.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadConfigurationResult(
    /** Validated feedback upload service origin. */
    @JsonProperty("apiUrl") String apiUrl,
    /** Fixed safe text that explains why the configured destination is invalid. */
    @JsonProperty("errorMessage") String errorMessage
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    FeedbackUploadConfigurationResult {}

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
        private String apiUrl;
        private String errorMessage;

        /**
         * Sets the {@code apiUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder apiUrl(String value) {
            this.apiUrl = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder errorMessage(String value) {
            this.errorMessage = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadConfigurationResult build() {
            return new FeedbackUploadConfigurationResult(apiUrl, errorMessage);
        }
    }
}

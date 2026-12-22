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
 * Metadata describing an enterprise or organization custom model configured in Copilot.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ModelCustomModel(
    /** Name of the enterprise or organization that owns this custom model. */
    @JsonProperty("ownerName") String ownerName,
    /** Type of owner for this custom model, such as `enterprise` or `organization`. */
    @JsonProperty("ownerType") String ownerType,
    /** Configured API key name associated with this custom model. */
    @JsonProperty("keyName") String keyName,
    /** Upstream model provider label for this custom model, such as `Azure OpenAI` or `Anthropic`. */
    @JsonProperty("provider") String provider
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ModelCustomModel {}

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
        private String ownerName;
        private String ownerType;
        private String keyName;
        private String provider;

        /**
         * Sets the {@code ownerName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerName(String value) {
            this.ownerName = value;
            return this;
        }

        /**
         * Sets the {@code ownerType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerType(String value) {
            this.ownerType = value;
            return this;
        }

        /**
         * Sets the {@code keyName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder keyName(String value) {
            this.keyName = value;
            return this;
        }

        /**
         * Sets the {@code provider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder provider(String value) {
            this.provider = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelCustomModel build() {
            return new ModelCustomModel(ownerName, ownerType, keyName, provider);
        }
    }
}

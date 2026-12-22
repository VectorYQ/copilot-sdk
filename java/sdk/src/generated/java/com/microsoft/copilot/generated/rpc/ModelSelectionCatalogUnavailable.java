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
 * Runtime categorization for an unavailable model, including absent catalog identities.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelSelectionCatalogUnavailable(
    /** Source index into models, omitted for synthetic subscription entries. */
    @JsonProperty("catalogIndex") Long catalogIndex,
    /** Model identity. */
    @JsonProperty("id") String id,
    /** Catalog name, or the built-in identity when no catalog entry exists. */
    @JsonProperty("name") String name,
    /** Runtime availability reason. */
    @JsonProperty("reason") String reason,
    /** Runtime policy reason description. */
    @JsonProperty("reasonLabel") String reasonLabel,
    /** Premium-request multiplier. */
    @JsonProperty("multiplier") Double multiplier,
    /** Token billing price category, when known. */
    @JsonProperty("priceCategory") String priceCategory
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelSelectionCatalogUnavailable {}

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
        private Long catalogIndex;
        private String id;
        private String name;
        private String reason;
        private String reasonLabel;
        private Double multiplier;
        private String priceCategory;

        /**
         * Sets the {@code catalogIndex} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder catalogIndex(Long value) {
            this.catalogIndex = value;
            return this;
        }

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reason(String value) {
            this.reason = value;
            return this;
        }

        /**
         * Sets the {@code reasonLabel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasonLabel(String value) {
            this.reasonLabel = value;
            return this;
        }

        /**
         * Sets the {@code multiplier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder multiplier(Double value) {
            this.multiplier = value;
            return this;
        }

        /**
         * Sets the {@code priceCategory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder priceCategory(String value) {
            this.priceCategory = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelSelectionCatalogUnavailable build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (name == null) throw new IllegalStateException("Missing required property: name");
            if (reason == null) throw new IllegalStateException("Missing required property: reason");
            if (reasonLabel == null) throw new IllegalStateException("Missing required property: reasonLabel");
            if (multiplier == null) throw new IllegalStateException("Missing required property: multiplier");
            return new ModelSelectionCatalogUnavailable(catalogIndex, id, name, reason, reasonLabel, multiplier, priceCategory);
        }
    }
}

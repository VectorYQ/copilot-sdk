/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.List;

/**
 * Runtime policy for one cached catalog entry.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelSelectionCatalogEntry(
    /** Raw model metadata, using the catalog's capability and billing field names.
This contains catalog data only, never authentication or session state. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("metadata") Object metadata,
    /** Whether this source participates after catalog exclusions and registered-model deduplication.
This precedes selection exclusions and allowed-model policy. */
    @JsonProperty("includedInCatalog") Boolean includedInCatalog,
    /** Whether this entry survives selection exclusions and runtime allowed-model policy before categorization. */
    @JsonProperty("admitted") Boolean admitted,
    /** Model identity. */
    @JsonProperty("modelId") String modelId,
    /** Provider identity, when the catalog qualifies the model. */
    @JsonProperty("providerId") String providerId,
    /** Premium-request multiplier for this exact catalog entry. */
    @JsonProperty("multiplier") Double multiplier,
    /** Whether runtime policy requires user enablement for this catalog entry. */
    @JsonProperty("needsEnablement") Boolean needsEnablement,
    /** Entitled reasoning choices, empty when the runtime controls reasoning per turn. */
    @JsonProperty("reasoningEfforts") List<String> reasoningEfforts,
    /** Default reasoning effort, when a reasoning choice exists. */
    @JsonProperty("defaultReasoningEffort") String defaultReasoningEffort,
    /** Runtime reasoning control kind: reasoning or effort. */
    @JsonProperty("reasoningPickerType") String reasoningPickerType,
    /** Whether this identity routes to a concrete model per turn. */
    @JsonProperty("routing") Boolean routing,
    /** Whether this identity executes a Fusion workflow. */
    @JsonProperty("fusion") Boolean fusion,
    /** Whether default-context pricing may include the one-hour cache write price. */
    @JsonProperty("showOneHourCacheWritePriceDefault") Boolean showOneHourCacheWritePriceDefault,
    /** Whether long-context pricing may include the one-hour cache write price. */
    @JsonProperty("showOneHourCacheWritePriceLong") Boolean showOneHourCacheWritePriceLong
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelSelectionCatalogEntry {}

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
        private Object metadata;
        private boolean $presence0;
        private Boolean includedInCatalog;
        private Boolean admitted;
        private String modelId;
        private String providerId;
        private Double multiplier;
        private Boolean needsEnablement;
        private List<String> reasoningEfforts;
        private String defaultReasoningEffort;
        private String reasoningPickerType;
        private Boolean routing;
        private Boolean fusion;
        private Boolean showOneHourCacheWritePriceDefault;
        private Boolean showOneHourCacheWritePriceLong;

        /**
         * Sets the {@code metadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder metadata(Object value) {
            this.metadata = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code includedInCatalog} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includedInCatalog(Boolean value) {
            this.includedInCatalog = value;
            return this;
        }

        /**
         * Sets the {@code admitted} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder admitted(Boolean value) {
            this.admitted = value;
            return this;
        }

        /**
         * Sets the {@code modelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelId(String value) {
            this.modelId = value;
            return this;
        }

        /**
         * Sets the {@code providerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder providerId(String value) {
            this.providerId = value;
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
         * Sets the {@code needsEnablement} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder needsEnablement(Boolean value) {
            this.needsEnablement = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEfforts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasoningEfforts(List<String> value) {
            this.reasoningEfforts = value;
            return this;
        }

        /**
         * Sets the {@code defaultReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder defaultReasoningEffort(String value) {
            this.defaultReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code reasoningPickerType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasoningPickerType(String value) {
            this.reasoningPickerType = value;
            return this;
        }

        /**
         * Sets the {@code routing} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder routing(Boolean value) {
            this.routing = value;
            return this;
        }

        /**
         * Sets the {@code fusion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fusion(Boolean value) {
            this.fusion = value;
            return this;
        }

        /**
         * Sets the {@code showOneHourCacheWritePriceDefault} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder showOneHourCacheWritePriceDefault(Boolean value) {
            this.showOneHourCacheWritePriceDefault = value;
            return this;
        }

        /**
         * Sets the {@code showOneHourCacheWritePriceLong} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder showOneHourCacheWritePriceLong(Boolean value) {
            this.showOneHourCacheWritePriceLong = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelSelectionCatalogEntry build() {
            if (!$presence0) throw new IllegalStateException("Missing required property: metadata");
            if (includedInCatalog == null) throw new IllegalStateException("Missing required property: includedInCatalog");
            if (admitted == null) throw new IllegalStateException("Missing required property: admitted");
            if (modelId == null) throw new IllegalStateException("Missing required property: modelId");
            if (multiplier == null) throw new IllegalStateException("Missing required property: multiplier");
            if (needsEnablement == null) throw new IllegalStateException("Missing required property: needsEnablement");
            if (reasoningEfforts == null) throw new IllegalStateException("Missing required property: reasoningEfforts");
            if (reasoningPickerType == null) throw new IllegalStateException("Missing required property: reasoningPickerType");
            if (routing == null) throw new IllegalStateException("Missing required property: routing");
            if (fusion == null) throw new IllegalStateException("Missing required property: fusion");
            if (showOneHourCacheWritePriceDefault == null) throw new IllegalStateException("Missing required property: showOneHourCacheWritePriceDefault");
            if (showOneHourCacheWritePriceLong == null) throw new IllegalStateException("Missing required property: showOneHourCacheWritePriceLong");
            return new ModelSelectionCatalogEntry(metadata, includedInCatalog, admitted, modelId, providerId, multiplier, needsEnablement, reasoningEfforts, defaultReasoningEffort, reasoningPickerType, routing, fusion, showOneHourCacheWritePriceDefault, showOneHourCacheWritePriceLong);
        }
    }
}

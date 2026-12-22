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
 * Catalog facts used by default resolution, with the original catalog field names.
Other catalog fields do not affect resolution and are ignored on input.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelDefaultResolutionCatalogEntry(
    /** Model identifier. */
    @JsonProperty("id") String id,
    /** Display name used in limitation warnings. */
    @JsonProperty("name") String name,
    /** Provider identity used to validate saved provider/model pairs. */
    @JsonProperty("modelProviderId") String modelProviderId,
    /** Preview models cannot satisfy a saved family alias. */
    @JsonProperty("preview") Boolean preview,
    /** Billing facts used to select an eligible default. */
    @JsonProperty("billing") ModelDefaultResolutionBilling billing,
    /** Catalog policy state. */
    @JsonProperty("policy") ModelDefaultResolutionPolicy policy,
    /** Issues used for availability, family aliases, and limitation warnings. */
    @JsonProperty("issues") List<ModelDefaultResolutionIssue> issues,
    /** False excludes a provider model from default fallback. */
    @JsonProperty("model_picker_enabled") Boolean modelPickerEnabled,
    /** Presence allows warn-only issues on a custom model. */
    @JsonProperty("custom_model") ModelDefaultResolutionCustomModel customModel
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelDefaultResolutionCatalogEntry {}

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
        private String id;
        private String name;
        private String modelProviderId;
        private Boolean preview;
        private ModelDefaultResolutionBilling billing;
        private ModelDefaultResolutionPolicy policy;
        private List<ModelDefaultResolutionIssue> issues;
        private Boolean modelPickerEnabled;
        private ModelDefaultResolutionCustomModel customModel;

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
         * Sets the {@code modelProviderId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelProviderId(String value) {
            this.modelProviderId = value;
            return this;
        }

        /**
         * Sets the {@code preview} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder preview(Boolean value) {
            this.preview = value;
            return this;
        }

        /**
         * Sets the {@code billing} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder billing(ModelDefaultResolutionBilling value) {
            this.billing = value;
            return this;
        }

        /**
         * Sets the {@code policy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policy(ModelDefaultResolutionPolicy value) {
            this.policy = value;
            return this;
        }

        /**
         * Sets the {@code issues} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder issues(List<ModelDefaultResolutionIssue> value) {
            this.issues = value;
            return this;
        }

        /**
         * Sets the {@code model_picker_enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelPickerEnabled(Boolean value) {
            this.modelPickerEnabled = value;
            return this;
        }

        /**
         * Sets the {@code custom_model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder customModel(ModelDefaultResolutionCustomModel value) {
            this.customModel = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelDefaultResolutionCatalogEntry build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (name == null) throw new IllegalStateException("Missing required property: name");
            return new ModelDefaultResolutionCatalogEntry(id, name, modelProviderId, preview, billing, policy, issues, modelPickerEnabled, customModel);
        }
    }
}

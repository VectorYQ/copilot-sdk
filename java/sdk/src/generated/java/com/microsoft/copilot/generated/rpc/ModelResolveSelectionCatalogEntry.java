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
 * Catalog facts used to resolve the selected model.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ModelResolveSelectionCatalogEntry.$NullableDeserializer.class)
record ModelResolveSelectionCatalogEntry(
    /** Model identifier. */
    @JsonProperty("id") String id,
    /** Display name for diagnostic messages. */
    @JsonProperty("name") String name,
    /** Provider identity attached to this model. */
    @JsonProperty("modelProviderId") String modelProviderId,
    /** Provider metadata, including a fallback provider identity. */
    @JsonProperty("provider") Object provider,
    /** Preview state used for family aliases. */
    @JsonProperty("preview") Boolean preview,
    /** Billing facts used for default selection. */
    @JsonProperty("billing") ModelDefaultResolutionBilling billing,
    /** Catalog policy state. */
    @JsonProperty("policy") ModelDefaultResolutionPolicy policy,
    /** Availability and limitation advisories. */
    @JsonProperty("issues") List<ModelDefaultResolutionIssue> issues,
    /** Whether this model is eligible for picker fallback. */
    @JsonProperty("model_picker_enabled") Boolean modelPickerEnabled,
    /** Presence identifies a custom model. */
    @JsonProperty("custom_model") ModelDefaultResolutionCustomModel customModel,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelResolveSelectionCatalogEntry { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private String id;
        private String name;
        private String modelProviderId;
        private Object provider;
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
         * Sets the {@code provider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder provider(Object value) {
            this.provider = WireJson.trackNull(this.$explicitNulls, "provider", value);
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
        public ModelResolveSelectionCatalogEntry build() {
            return new ModelResolveSelectionCatalogEntry(WireJson.required(id, "id"), name, modelProviderId, provider, preview, billing, policy, issues, modelPickerEnabled, customModel,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, provider == null ? "provider" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ModelResolveSelectionCatalogEntry> {
        @Override
        public ModelResolveSelectionCatalogEntry deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ModelResolveSelectionCatalogEntry.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "provider");
            return new ModelResolveSelectionCatalogEntry(WireJson.readProperty(context, tree, "id", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "modelProviderId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "provider", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "preview", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "billing", new com.fasterxml.jackson.core.type.TypeReference<ModelDefaultResolutionBilling>() {}), WireJson.readProperty(context, tree, "policy", new com.fasterxml.jackson.core.type.TypeReference<ModelDefaultResolutionPolicy>() {}), WireJson.readProperty(context, tree, "issues", new com.fasterxml.jackson.core.type.TypeReference<List<ModelDefaultResolutionIssue>>() {}), WireJson.readProperty(context, tree, "model_picker_enabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "custom_model", new com.fasterxml.jackson.core.type.TypeReference<ModelDefaultResolutionCustomModel>() {}), $explicitNulls);
        }
    }
}

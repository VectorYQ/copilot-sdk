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
import java.util.List;

/**
 * One model-list result for a watch.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ModelListWatchOutcome.$NullableDeserializer.class)
record ModelListWatchOutcome(
    /** Outcome kind. */
    @JsonProperty("type") ModelListWatchOutcomeType type,
    /** Available models, with the same entries as `session.model.list`. Present on success. */
    @JsonProperty("list") List<Object> list,
    /** Cost categories for the full catalog, as `id` and `priceCategory` pairs. */
    @JsonProperty("modelPriceCategories") List<Object> modelPriceCategories,
    /** Quota snapshots keyed by quota type. */
    @JsonProperty("quotaSnapshots") Object quotaSnapshots,
    /** Auto routing metadata for the account. */
    @JsonProperty("auto") Object auto,
    /** Whether dynamic Auto tiers are enabled for the session. */
    @JsonProperty("dynamicAutoTiers") Boolean dynamicAutoTiers,
    /** Login of the account whose credentials listed the catalog. */
    @JsonProperty("resolvedAuthLogin") String resolvedAuthLogin,
    /** True on a list that predates the session's Copilot credentials and has no owner yet. */
    @JsonProperty("awaitingCopilotAuth") Boolean awaitingCopilotAuth,
    /** Failure details. Present on error. */
    @JsonProperty("error") ModelListWatchError error,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelListWatchOutcome { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ModelListWatchOutcomeType type;
        private List<Object> list;
        private List<Object> modelPriceCategories;
        private Object quotaSnapshots;
        private boolean $presence3;
        private Object auto;
        private boolean $presence4;
        private Boolean dynamicAutoTiers;
        private String resolvedAuthLogin;
        private Boolean awaitingCopilotAuth;
        private ModelListWatchError error;

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(ModelListWatchOutcomeType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code list} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder list(List<Object> value) {
            this.list = value;
            return this;
        }

        /**
         * Sets the {@code modelPriceCategories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelPriceCategories(List<Object> value) {
            this.modelPriceCategories = value;
            return this;
        }

        /**
         * Sets the {@code quotaSnapshots} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder quotaSnapshots(Object value) {
            this.quotaSnapshots = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code auto} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder auto(Object value) {
            this.auto = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code dynamicAutoTiers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder dynamicAutoTiers(Boolean value) {
            this.dynamicAutoTiers = value;
            return this;
        }

        /**
         * Sets the {@code resolvedAuthLogin} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resolvedAuthLogin(String value) {
            this.resolvedAuthLogin = value;
            return this;
        }

        /**
         * Sets the {@code awaitingCopilotAuth} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder awaitingCopilotAuth(Boolean value) {
            this.awaitingCopilotAuth = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder error(ModelListWatchError value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchOutcome build() {
            if (type == null) throw new IllegalStateException("Missing required property: type");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && quotaSnapshots == null) $explicitNulls.add("quotaSnapshots");
            if ($presence4 && auto == null) $explicitNulls.add("auto");
            return new ModelListWatchOutcome(type, list, modelPriceCategories, quotaSnapshots, auto, dynamicAutoTiers, resolvedAuthLogin, awaitingCopilotAuth, error, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("quotaSnapshots") && quotaSnapshots == null) values.put("quotaSnapshots", null);
        if ($explicitNulls.contains("auto") && auto == null) values.put("auto", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ModelListWatchOutcome> {
        @Override
        public ModelListWatchOutcome deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(ModelListWatchOutcome.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("quotaSnapshots") && tree.get("quotaSnapshots").isNull()) $explicitNulls.add("quotaSnapshots");
            if (tree.has("auto") && tree.get("auto").isNull()) $explicitNulls.add("auto");
            return new ModelListWatchOutcome(readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<ModelListWatchOutcomeType>() {}), readProperty(context, tree, "list", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), readProperty(context, tree, "modelPriceCategories", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), readProperty(context, tree, "quotaSnapshots", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "auto", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "dynamicAutoTiers", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "resolvedAuthLogin", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "awaitingCopilotAuth", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<ModelListWatchError>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

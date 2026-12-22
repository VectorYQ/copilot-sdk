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
 * Retained outcome of the original host's extension reconciliation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ExtensionsHostReconciliation.$NullableDeserializer.class)
record ExtensionsHostReconciliation(
    /** Current host preference. */
    @JsonProperty("mode") ExtensionHostMode mode,
    /** Shared configuration revision within this runtime host. */
    @JsonProperty("configurationRevision") Long configurationRevision,
    /** Admission or completion remains pending. */
    @JsonProperty("pending") Boolean pending,
    /** Running count after completion or adoption. Absent before any outcome. */
    @JsonProperty("runningCount") Long runningCount,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ExtensionsHostReconciliation { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ExtensionHostMode mode;
        private Long configurationRevision;
        private Boolean pending;
        private Long runningCount;
        private boolean $presence3;

        /**
         * Sets the {@code mode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mode(ExtensionHostMode value) {
            this.mode = value;
            return this;
        }

        /**
         * Sets the {@code configurationRevision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configurationRevision(Long value) {
            this.configurationRevision = value;
            return this;
        }

        /**
         * Sets the {@code pending} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pending(Boolean value) {
            this.pending = value;
            return this;
        }

        /**
         * Sets the {@code runningCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder runningCount(Long value) {
            this.runningCount = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ExtensionsHostReconciliation build() {
            if (mode == null) throw new IllegalStateException("Missing required property: mode");
            if (configurationRevision == null) throw new IllegalStateException("Missing required property: configurationRevision");
            if (pending == null) throw new IllegalStateException("Missing required property: pending");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && runningCount == null) $explicitNulls.add("runningCount");
            return new ExtensionsHostReconciliation(mode, configurationRevision, pending, runningCount, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("runningCount") && runningCount == null) values.put("runningCount", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ExtensionsHostReconciliation> {
        @Override
        public ExtensionsHostReconciliation deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(ExtensionsHostReconciliation.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("runningCount") && tree.get("runningCount").isNull()) $explicitNulls.add("runningCount");
            return new ExtensionsHostReconciliation(readProperty(context, tree, "mode", new com.fasterxml.jackson.core.type.TypeReference<ExtensionHostMode>() {}), readProperty(context, tree, "configurationRevision", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), readProperty(context, tree, "pending", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "runningCount", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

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
 * Canonical extension policy and readiness for an existing local session.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ExtensionsHostState.$NullableDeserializer.class)
record ExtensionsHostState(
    /** Configuration directory from the canonical session settings, when set. */
    @JsonProperty("configDir") String configDir,
    /** An SDK create or resume explicitly disabled extensions for this session. */
    @JsonProperty("userOptedOut") Boolean userOptedOut,
    /** Extension configuration, session negotiation, or initial extension startup remains active. */
    @JsonProperty("initialStartupPending") Boolean initialStartupPending,
    /** Retained extension outcome when the original application supplies readiness. */
    @JsonProperty("reconciliation") ExtensionsHostReconciliation reconciliation,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ExtensionsHostState { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String configDir;
        private boolean $presence0;
        private Boolean userOptedOut;
        private Boolean initialStartupPending;
        private ExtensionsHostReconciliation reconciliation;
        private boolean $presence3;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configDir(String value) {
            this.configDir = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code userOptedOut} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userOptedOut(Boolean value) {
            this.userOptedOut = value;
            return this;
        }

        /**
         * Sets the {@code initialStartupPending} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialStartupPending(Boolean value) {
            this.initialStartupPending = value;
            return this;
        }

        /**
         * Sets the {@code reconciliation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reconciliation(ExtensionsHostReconciliation value) {
            this.reconciliation = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ExtensionsHostState build() {
            if (userOptedOut == null) throw new IllegalStateException("Missing required property: userOptedOut");
            if (initialStartupPending == null) throw new IllegalStateException("Missing required property: initialStartupPending");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && configDir == null) $explicitNulls.add("configDir");
            if ($presence3 && reconciliation == null) $explicitNulls.add("reconciliation");
            return new ExtensionsHostState(configDir, userOptedOut, initialStartupPending, reconciliation, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("configDir") && configDir == null) values.put("configDir", null);
        if ($explicitNulls.contains("reconciliation") && reconciliation == null) values.put("reconciliation", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ExtensionsHostState> {
        @Override
        public ExtensionsHostState deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(ExtensionsHostState.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("configDir") && tree.get("configDir").isNull()) $explicitNulls.add("configDir");
            if (tree.has("reconciliation") && tree.get("reconciliation").isNull()) $explicitNulls.add("reconciliation");
            return new ExtensionsHostState(readProperty(context, tree, "configDir", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "userOptedOut", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "initialStartupPending", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "reconciliation", new com.fasterxml.jackson.core.type.TypeReference<ExtensionsHostReconciliation>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

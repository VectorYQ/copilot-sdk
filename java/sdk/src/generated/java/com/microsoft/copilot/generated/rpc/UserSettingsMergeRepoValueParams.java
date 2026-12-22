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
 * The user layer and the repository layer to fold together.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsMergeRepoValueParams.$NullableDeserializer.class)
record UserSettingsMergeRepoValueParams(
    /** The user's settings, already resolved against any managed layer. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("userSettings") Object userSettings,
    /** The repository's checked-in settings layer. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("repoSettings") Object repoSettings,
    /** Root of the repository the layer was read from. When present, the repository's relative `directory` marketplaces are resolved against it before the merge. */
    @JsonProperty("repoRoot") String repoRoot,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsMergeRepoValueParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object userSettings;
        private boolean $presence0;
        private Object repoSettings;
        private boolean $presence1;
        private String repoRoot;
        private boolean $presence2;

        /**
         * Sets the {@code userSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userSettings(Object value) {
            this.userSettings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code repoSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoSettings(Object value) {
            this.repoSettings = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code repoRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoRoot(String value) {
            this.repoRoot = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMergeRepoValueParams build() {
            if (!$presence0) throw new IllegalStateException("Missing required property: userSettings");
            if (!$presence1) throw new IllegalStateException("Missing required property: repoSettings");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && repoRoot == null) $explicitNulls.add("repoRoot");
            return new UserSettingsMergeRepoValueParams(userSettings, repoSettings, repoRoot, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("repoRoot") && repoRoot == null) values.put("repoRoot", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsMergeRepoValueParams> {
        @Override
        public UserSettingsMergeRepoValueParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(UserSettingsMergeRepoValueParams.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("repoRoot") && tree.get("repoRoot").isNull()) $explicitNulls.add("repoRoot");
            return new UserSettingsMergeRepoValueParams(readProperty(context, tree, "userSettings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "repoSettings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "repoRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

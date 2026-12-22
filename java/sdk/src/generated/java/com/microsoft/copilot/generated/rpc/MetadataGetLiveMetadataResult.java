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
 * Identifying metadata held by the live session, read without workspace I/O or execution-directory restoration.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = MetadataGetLiveMetadataResult.$NullableDeserializer.class)
record MetadataGetLiveMetadataResult(
    /** ISO 8601 time when the session started. */
    @JsonProperty("startTime") String startTime,
    /** Current session summary, when one is set. */
    @JsonProperty("summary") String summary,
    /** SDK client name that identifies the session's consumer, when one is set. */
    @JsonProperty("clientName") String clientName,
    /** Repository name in the session's current options, when one is set. */
    @JsonProperty("repositoryName") String repositoryName,
    /** ID of the parent session that spawned this detached session, when the session is detached. */
    @JsonProperty("detachedFromSpawningParentSessionId") String detachedFromSpawningParentSessionId,
    /** Whether the host granted authoritative trust to the session's workspace. False when trust comes only from persisted folder-trust state. */
    @JsonProperty("authoritativeWorkspaceTrust") Boolean authoritativeWorkspaceTrust,
    /** Whether runtime discovery of supported configuration is enabled for the session. */
    @JsonProperty("enableConfigDiscovery") Boolean enableConfigDiscovery,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    MetadataGetLiveMetadataResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String startTime;
        private String summary;
        private boolean $presence1;
        private String clientName;
        private boolean $presence2;
        private String repositoryName;
        private boolean $presence3;
        private String detachedFromSpawningParentSessionId;
        private boolean $presence4;
        private Boolean authoritativeWorkspaceTrust;
        private Boolean enableConfigDiscovery;

        /**
         * Sets the {@code startTime} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder startTime(String value) {
            this.startTime = value;
            return this;
        }

        /**
         * Sets the {@code summary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder summary(String value) {
            this.summary = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code clientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientName(String value) {
            this.clientName = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code repositoryName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repositoryName(String value) {
            this.repositoryName = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code detachedFromSpawningParentSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder detachedFromSpawningParentSessionId(String value) {
            this.detachedFromSpawningParentSessionId = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code authoritativeWorkspaceTrust} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authoritativeWorkspaceTrust(Boolean value) {
            this.authoritativeWorkspaceTrust = value;
            return this;
        }

        /**
         * Sets the {@code enableConfigDiscovery} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enableConfigDiscovery(Boolean value) {
            this.enableConfigDiscovery = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public MetadataGetLiveMetadataResult build() {
            if (startTime == null) throw new IllegalStateException("Missing required property: startTime");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && summary == null) $explicitNulls.add("summary");
            if ($presence2 && clientName == null) $explicitNulls.add("clientName");
            if ($presence3 && repositoryName == null) $explicitNulls.add("repositoryName");
            if ($presence4 && detachedFromSpawningParentSessionId == null) $explicitNulls.add("detachedFromSpawningParentSessionId");
            return new MetadataGetLiveMetadataResult(startTime, summary, clientName, repositoryName, detachedFromSpawningParentSessionId, authoritativeWorkspaceTrust, enableConfigDiscovery, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("summary") && summary == null) values.put("summary", null);
        if ($explicitNulls.contains("clientName") && clientName == null) values.put("clientName", null);
        if ($explicitNulls.contains("repositoryName") && repositoryName == null) values.put("repositoryName", null);
        if ($explicitNulls.contains("detachedFromSpawningParentSessionId") && detachedFromSpawningParentSessionId == null) values.put("detachedFromSpawningParentSessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<MetadataGetLiveMetadataResult> {
        @Override
        public MetadataGetLiveMetadataResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(MetadataGetLiveMetadataResult.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("summary") && tree.get("summary").isNull()) $explicitNulls.add("summary");
            if (tree.has("clientName") && tree.get("clientName").isNull()) $explicitNulls.add("clientName");
            if (tree.has("repositoryName") && tree.get("repositoryName").isNull()) $explicitNulls.add("repositoryName");
            if (tree.has("detachedFromSpawningParentSessionId") && tree.get("detachedFromSpawningParentSessionId").isNull()) $explicitNulls.add("detachedFromSpawningParentSessionId");
            return new MetadataGetLiveMetadataResult(readProperty(context, tree, "startTime", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "summary", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "repositoryName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "detachedFromSpawningParentSessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "authoritativeWorkspaceTrust", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "enableConfigDiscovery", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

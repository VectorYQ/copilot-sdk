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
 * Canvas available in the current session.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = DiscoveredCanvas.$NullableDeserializer.class)
public record DiscoveredCanvas(
    /** Human-readable canvas name */
    @JsonProperty("displayName") String displayName,
    /** Short, single-sentence description shown to the agent in canvas catalogs. */
    @JsonProperty("description") String description,
    /** Host-local PNG path for the canvas icon, when supplied */
    @JsonProperty("icon") String icon,
    /** JSON Schema for canvas open input */
    @JsonProperty("inputSchema") Object inputSchema,
    /** Actions the agent or host may invoke on an open instance */
    @JsonProperty("actions") List<CanvasAction> actions,
    /** Owning provider identifier */
    @JsonProperty("extensionId") String extensionId,
    /** Owning extension display name, when available */
    @JsonProperty("extensionName") String extensionName,
    /** Provider-local canvas identifier */
    @JsonProperty("canvasId") String canvasId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public DiscoveredCanvas { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private String displayName;
        private String description;
        private String icon;
        private Object inputSchema;
        private List<CanvasAction> actions;
        private String extensionId;
        private String extensionName;
        private String canvasId;

        /**
         * Sets the {@code displayName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayName(String value) {
            this.displayName = value;
            return this;
        }

        /**
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code icon} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder icon(String value) {
            this.icon = value;
            return this;
        }

        /**
         * Sets the {@code inputSchema} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder inputSchema(Object value) {
            this.inputSchema = WireJson.trackNull(this.$explicitNulls, "inputSchema", value);
            return this;
        }

        /**
         * Sets the {@code actions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder actions(List<CanvasAction> value) {
            this.actions = value;
            return this;
        }

        /**
         * Sets the {@code extensionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder extensionId(String value) {
            this.extensionId = value;
            return this;
        }

        /**
         * Sets the {@code extensionName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder extensionName(String value) {
            this.extensionName = value;
            return this;
        }

        /**
         * Sets the {@code canvasId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder canvasId(String value) {
            this.canvasId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public DiscoveredCanvas build() {
            return new DiscoveredCanvas(WireJson.required(displayName, "displayName"), WireJson.required(description, "description"), icon, inputSchema, actions,
                    WireJson.required(extensionId, "extensionId"), extensionName, WireJson.required(canvasId, "canvasId"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, inputSchema == null ? "inputSchema" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<DiscoveredCanvas> {
        @Override
        public DiscoveredCanvas deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, DiscoveredCanvas.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "inputSchema");
            return new DiscoveredCanvas(WireJson.readProperty(context, tree, "displayName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "description", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "icon", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "inputSchema", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "actions", new com.fasterxml.jackson.core.type.TypeReference<List<CanvasAction>>() {}), WireJson.readProperty(context, tree, "extensionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "extensionName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "canvasId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

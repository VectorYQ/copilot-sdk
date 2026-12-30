/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * A tool invocation request from the assistant
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AssistantMessageToolRequest.$NullableDeserializer.class)
public record AssistantMessageToolRequest(
    /** Unique identifier for this tool call */
    @JsonProperty("toolCallId") String toolCallId,
    /** Name of the tool being invoked */
    @JsonProperty("name") String name,
    /** Arguments to pass to the tool, format depends on the tool */
    @JsonProperty("arguments") Object arguments,
    /** Tool call type: "function" for standard tool calls, "custom" for grammar-based tool calls. Defaults to "function" when absent. */
    @JsonProperty("type") AssistantMessageToolRequestType type,
    /** Human-readable display title for the tool */
    @JsonProperty("toolTitle") String toolTitle,
    /** Configured key of the MCP server hosting this tool. Legacy events may contain the display name instead. */
    @JsonProperty("mcpServerName") String mcpServerName,
    /** Original tool name on the MCP server, when the tool is an MCP tool */
    @JsonProperty("mcpToolName") String mcpToolName,
    /** Resolved intention summary describing what this specific call does */
    @JsonProperty("intentionSummary") String intentionSummary,
    /** Hosted program that requested this client tool call */
    @JsonProperty("caller") AssistantMessageToolRequestCaller caller,
    /** Explicitly configured MCP server display name. */
    @JsonProperty("mcpServerDisplayName") String mcpServerDisplayName,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public AssistantMessageToolRequest { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String toolCallId;
        private String name;
        private Object arguments;
        private AssistantMessageToolRequestType type;
        private String toolTitle;
        private String mcpServerName;
        private String mcpToolName;
        private String intentionSummary;
        private AssistantMessageToolRequestCaller caller;
        private String mcpServerDisplayName;

        /**
         * Sets the {@code toolCallId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolCallId(String value) {
            this.toolCallId = value;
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
         * Sets the {@code arguments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder arguments(Object value) {
            this.arguments = WireJson.trackNull(this.$explicitNulls, "arguments", value);
            return this;
        }

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder type(AssistantMessageToolRequestType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code toolTitle} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolTitle(String value) {
            this.toolTitle = value;
            return this;
        }

        /**
         * Sets the {@code mcpServerName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpServerName(String value) {
            this.mcpServerName = value;
            return this;
        }

        /**
         * Sets the {@code mcpToolName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpToolName(String value) {
            this.mcpToolName = value;
            return this;
        }

        /**
         * Sets the {@code intentionSummary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder intentionSummary(String value) {
            this.intentionSummary = WireJson.trackNull(this.$explicitNulls, "intentionSummary", value);
            return this;
        }

        /**
         * Sets the {@code caller} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder caller(AssistantMessageToolRequestCaller value) {
            this.caller = value;
            return this;
        }

        /**
         * Sets the {@code mcpServerDisplayName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpServerDisplayName(String value) {
            this.mcpServerDisplayName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AssistantMessageToolRequest build() {
            return new AssistantMessageToolRequest(WireJson.required(toolCallId, "toolCallId"), WireJson.required(name, "name"), arguments, type, toolTitle, mcpServerName, mcpToolName,
                    intentionSummary, caller, mcpServerDisplayName, WireJson.explicitNulls($explicitNulls::contains, "arguments", "intentionSummary"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, arguments == null ? "arguments" : null, intentionSummary == null ? "intentionSummary" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AssistantMessageToolRequest> {
        @Override
        public AssistantMessageToolRequest deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AssistantMessageToolRequest.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "arguments", "intentionSummary");
            return new AssistantMessageToolRequest(WireJson.readProperty(context, tree, "toolCallId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "arguments", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<AssistantMessageToolRequestType>() {}), WireJson.readProperty(context, tree, "toolTitle", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "mcpServerName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "mcpToolName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "intentionSummary", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "caller", new com.fasterxml.jackson.core.type.TypeReference<AssistantMessageToolRequestCaller>() {}), WireJson.readProperty(context, tree, "mcpServerDisplayName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.Map;

/**
 * Tool execution result on success
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ToolExecutionCompleteResult.$NullableDeserializer.class)
public record ToolExecutionCompleteResult(
    /** Concise tool result text sent to the LLM for chat completion, potentially truncated for token efficiency */
    @JsonProperty("content") String content,
    /** Detailed tool result for UI/timeline display, preserving complete content such as diffs for most tools. Successful skill invocations intentionally use the concise model-facing content here; the authoritative skill body is carried by the corresponding skill invocation event. Falls back to content when absent. */
    @JsonProperty("detailedContent") String detailedContent,
    /** Tool names discovered by client-side tool search, preserved so replay restores the original tool-reference content. References do not grant execution permission. */
    @JsonProperty("toolReferences") List<String> toolReferences,
    /** Structured content blocks (text, images, audio, resources) returned by the tool in their native format */
    @JsonProperty("contents") List<Object> contents,
    /** Model-facing binary results (base64 inline or size-omitted markers) sent to the LLM for this tool call */
    @CopilotExperimental
    @JsonProperty("binaryResultsForLlm") List<Object> binaryResultsForLlm,
    /** MCP Apps UI resource content for rendering in a sandboxed iframe */
    @JsonProperty("uiResource") ToolExecutionCompleteUIResource uiResource,
    /** Structured content (arbitrary JSON) returned verbatim by the MCP tool */
    @JsonProperty("structuredContent") Object structuredContent,
    /** MCP `CallToolResult._meta` returned verbatim by an MCP Apps tool, for delivery to the app UI only; never sent to the model. Experimental. */
    @CopilotExperimental
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("mcpResultMeta") Map<String, Object> mcpResultMeta,
    /** Provider-neutral source material this tool makes available to the model as citable content. Persisted so it survives session resume. Experimental. */
    @CopilotExperimental
    @JsonProperty("citableSources") List<CitableSource> citableSources,
    /** FIDES IFC label projected from tool ingress metadata (MCP `CallToolResult._meta` or synthesized built-in ingress labels) — persisted as `{ ifc: ... }` (only the `ifc` key, not the whole `_meta`). Persisted so the FIDES IFC label survives session resume: the engine rehydrates accumulated taint by replaying these on load. Populated for ingress sources when FIDES IFC is on. Experimental. */
    @CopilotExperimental
    @JsonProperty("mcpMeta") Object mcpMeta,
    /** Sensitivity label the tool reported for its result, for display only; never sent to the model. Absent when the tool reported no label. Experimental. */
    @CopilotExperimental
    @JsonProperty("sensitivityLabel") SensitivityLabel sensitivityLabel,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ToolExecutionCompleteResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String content;
        private String detailedContent;
        private List<String> toolReferences;
        private List<Object> contents;
        private List<Object> binaryResultsForLlm;
        private ToolExecutionCompleteUIResource uiResource;
        private Object structuredContent;
        private Map<String, Object> mcpResultMeta;
        private List<CitableSource> citableSources;
        private Object mcpMeta;
        private SensitivityLabel sensitivityLabel;

        /**
         * Sets the {@code content} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder content(String value) {
            this.content = value;
            return this;
        }

        /**
         * Sets the {@code detailedContent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder detailedContent(String value) {
            this.detailedContent = value;
            return this;
        }

        /**
         * Sets the {@code toolReferences} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolReferences(List<String> value) {
            this.toolReferences = value;
            return this;
        }

        /**
         * Sets the {@code contents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder contents(List<Object> value) {
            this.contents = value;
            return this;
        }

        /**
         * Sets the {@code binaryResultsForLlm} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder binaryResultsForLlm(List<Object> value) {
            this.binaryResultsForLlm = value;
            return this;
        }

        /**
         * Sets the {@code uiResource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder uiResource(ToolExecutionCompleteUIResource value) {
            this.uiResource = value;
            return this;
        }

        /**
         * Sets the {@code structuredContent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder structuredContent(Object value) {
            this.structuredContent = WireJson.trackNull(this.$explicitNulls, "structuredContent", value);
            return this;
        }

        /**
         * Sets the {@code mcpResultMeta} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcpResultMeta(Map<String, Object> value) {
            this.mcpResultMeta = value;
            return this;
        }

        /**
         * Sets the {@code citableSources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder citableSources(List<CitableSource> value) {
            this.citableSources = value;
            return this;
        }

        /**
         * Sets the {@code mcpMeta} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcpMeta(Object value) {
            this.mcpMeta = WireJson.trackNull(this.$explicitNulls, "mcpMeta", value);
            return this;
        }

        /**
         * Sets the {@code sensitivityLabel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sensitivityLabel(SensitivityLabel value) {
            this.sensitivityLabel = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ToolExecutionCompleteResult build() {
            return new ToolExecutionCompleteResult(WireJson.required(content, "content"), detailedContent, toolReferences, contents, binaryResultsForLlm, uiResource, structuredContent, mcpResultMeta,
                    citableSources, mcpMeta, sensitivityLabel, WireJson.explicitNulls($explicitNulls::contains, "structuredContent", "mcpMeta"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, structuredContent == null ? "structuredContent" : null, mcpMeta == null ? "mcpMeta" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ToolExecutionCompleteResult> {
        @Override
        public ToolExecutionCompleteResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ToolExecutionCompleteResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "structuredContent", "mcpMeta");
            return new ToolExecutionCompleteResult(WireJson.readProperty(context, tree, "content", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "detailedContent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "toolReferences", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "contents", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), WireJson.readProperty(context, tree, "binaryResultsForLlm", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), WireJson.readProperty(context, tree, "uiResource", new com.fasterxml.jackson.core.type.TypeReference<ToolExecutionCompleteUIResource>() {}), WireJson.readProperty(context, tree, "structuredContent", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "mcpResultMeta", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "citableSources", new com.fasterxml.jackson.core.type.TypeReference<List<CitableSource>>() {}), WireJson.readProperty(context, tree, "mcpMeta", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "sensitivityLabel", new com.fasterxml.jackson.core.type.TypeReference<SensitivityLabel>() {}), $explicitNulls);
        }
    }
}

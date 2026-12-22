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
 * Parsing and MCP configuration materialization succeeded.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AgentsParseMarkdownResultSuccess extends AgentsParseMarkdownResult {

    @JsonProperty("kind")
    private final String kind = "success";

    @Override
    public String getKind() { return kind; }

    /** The authored values with parser defaults applied. */
    @JsonProperty("agent")
    private ParsedAgentMarkdown agent;

    /** Warnings for ignored or unsupported fields, in parser order. */
    @JsonProperty("warnings")
    private List<String> warnings;

    public ParsedAgentMarkdown getAgent() { return agent; }
    public void setAgent(ParsedAgentMarkdown agent) { this.agent = agent; }

    public List<String> getWarnings() { return warnings; }
    public void setWarnings(List<String> warnings) { this.warnings = warnings; }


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
        private ParsedAgentMarkdown agent;
        private List<String> warnings;

        /**
         * Sets the {@code agent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder agent(ParsedAgentMarkdown value) {
            this.agent = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsParseMarkdownResultSuccess build() {
            if (agent == null) throw new IllegalStateException("Missing required property: agent");
            if (warnings == null) throw new IllegalStateException("Missing required property: warnings");
            AgentsParseMarkdownResultSuccess instance = new AgentsParseMarkdownResultSuccess();
            instance.setAgent(agent);
            instance.setWarnings(warnings);
            return instance;
        }
    }
}

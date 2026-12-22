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
import java.util.Map;

/**
 * The authored values and parser defaults of an agent Markdown document.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ParsedAgentMarkdown(
    /** The authored name, or the parser's empty default. */
    @JsonProperty("name") String name,
    /** The display name, which defaults to the authored name. */
    @JsonProperty("displayName") String displayName,
    /** The required agent description. */
    @JsonProperty("description") String description,
    /** Allowed tool names. The default is all tools. */
    @JsonProperty("tools") List<String> tools,
    /** The Markdown body after the frontmatter. */
    @JsonProperty("prompt") String prompt,
    /** Materialized MCP server configurations, keyed by server name. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("mcpServers") Map<String, Object> mcpServers,
    /** Whether model-driven invocation is disabled. Defaults to false. */
    @JsonProperty("disableModelInvocation") Boolean disableModelInvocation,
    /** Whether users can select the agent. Defaults to true. */
    @JsonProperty("userInvocable") Boolean userInvocable,
    /** The scalar model name, absent when the author supplied a list. */
    @JsonProperty("model") String model,
    /** Authored model names in priority order, including a scalar as one entry. */
    @JsonProperty("models") List<String> models,
    /** Whether authored models are preferences or required constraints. */
    @JsonProperty("modelPolicy") AgentModelPolicy modelPolicy,
    /** The authored reasoning effort. */
    @JsonProperty("reasoningEffort") String reasoningEffort,
    /** Authored GitHub configuration, including additional authored properties. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("github") Map<String, Object> gitHub,
    /** Skill names to preload. */
    @JsonProperty("skills") List<String> skills,
    /** Whether to defer tool loading. */
    @JsonProperty("deferredToolLoading") Boolean deferredToolLoading,
    /** Whether the authored tool list is strict. */
    @JsonProperty("strictToolsList") Boolean strictToolsList,
    /** Whether to include repository custom instructions. */
    @JsonProperty("includeCustomInstructions") Boolean includeCustomInstructions,
    /** Normalized declarative hook actions, keyed by event name. */
    @JsonProperty("hooks") Map<String, List<Map<String, Object>>> hooks
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ParsedAgentMarkdown {}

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
        private String name;
        private String displayName;
        private String description;
        private List<String> tools;
        private String prompt;
        private Map<String, Object> mcpServers;
        private Boolean disableModelInvocation;
        private Boolean userInvocable;
        private String model;
        private List<String> models;
        private AgentModelPolicy modelPolicy;
        private String reasoningEffort;
        private Map<String, Object> gitHub;
        private List<String> skills;
        private Boolean deferredToolLoading;
        private Boolean strictToolsList;
        private Boolean includeCustomInstructions;
        private Map<String, List<Map<String, Object>>> hooks;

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
         * Sets the {@code displayName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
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
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code tools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder tools(List<String> value) {
            this.tools = value;
            return this;
        }

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code mcpServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpServers(Map<String, Object> value) {
            this.mcpServers = value;
            return this;
        }

        /**
         * Sets the {@code disableModelInvocation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder disableModelInvocation(Boolean value) {
            this.disableModelInvocation = value;
            return this;
        }

        /**
         * Sets the {@code userInvocable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userInvocable(Boolean value) {
            this.userInvocable = value;
            return this;
        }

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder model(String value) {
            this.model = value;
            return this;
        }

        /**
         * Sets the {@code models} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder models(List<String> value) {
            this.models = value;
            return this;
        }

        /**
         * Sets the {@code modelPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelPolicy(AgentModelPolicy value) {
            this.modelPolicy = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasoningEffort(String value) {
            this.reasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code github} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHub(Map<String, Object> value) {
            this.gitHub = value;
            return this;
        }

        /**
         * Sets the {@code skills} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder skills(List<String> value) {
            this.skills = value;
            return this;
        }

        /**
         * Sets the {@code deferredToolLoading} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deferredToolLoading(Boolean value) {
            this.deferredToolLoading = value;
            return this;
        }

        /**
         * Sets the {@code strictToolsList} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder strictToolsList(Boolean value) {
            this.strictToolsList = value;
            return this;
        }

        /**
         * Sets the {@code includeCustomInstructions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeCustomInstructions(Boolean value) {
            this.includeCustomInstructions = value;
            return this;
        }

        /**
         * Sets the {@code hooks} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hooks(Map<String, List<Map<String, Object>>> value) {
            this.hooks = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ParsedAgentMarkdown build() {
            if (name == null) throw new IllegalStateException("Missing required property: name");
            if (displayName == null) throw new IllegalStateException("Missing required property: displayName");
            if (description == null) throw new IllegalStateException("Missing required property: description");
            if (tools == null) throw new IllegalStateException("Missing required property: tools");
            if (prompt == null) throw new IllegalStateException("Missing required property: prompt");
            if (disableModelInvocation == null) throw new IllegalStateException("Missing required property: disableModelInvocation");
            if (userInvocable == null) throw new IllegalStateException("Missing required property: userInvocable");
            return new ParsedAgentMarkdown(name, displayName, description, tools, prompt, mcpServers, disableModelInvocation, userInvocable, model, models, modelPolicy, reasoningEffort, gitHub, skills, deferredToolLoading, strictToolsList, includeCustomInstructions, hooks);
        }
    }
}

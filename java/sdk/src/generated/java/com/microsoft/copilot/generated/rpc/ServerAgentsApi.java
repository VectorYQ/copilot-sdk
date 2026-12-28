/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.annotation.JsonSubTypes;
import com.fasterxml.jackson.annotation.JsonTypeInfo;
import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code agents} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerAgentsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAgentsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Validates an agent name against caller-visible custom agents and builtin names, with equivalent colon and slash namespaces. Does not discover or load agents; callers can check builtins first without consulting a custom-agent loader.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsValidateSpawnAgentNameResult> validateSpawnAgentName(AgentsValidateSpawnAgentNameParams params) {
        return caller.invoke("agents.validateSpawnAgentName", params, AgentsValidateSpawnAgentNameResult.class);
    }

    /**
     * Checks whether an agent name produces a usable filename, without filesystem access.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsValidateNameResult> validateName(AgentsValidateNameParams params) {
        return caller.invoke("agents.validateName", params, AgentsValidateNameResult.class);
    }

    /**
     * Validates a local working directory before spawn using the runtime host filesystem. All stat failures return cwd-not-found; a successful stat of a non-directory returns cwd-not-directory.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsValidateSpawnCwdResult> validateSpawnCwd(AgentsValidateSpawnCwdParams params) {
        return caller.invoke("agents.validateSpawnCwd", params, AgentsValidateSpawnCwdResult.class);
    }

    /**
     * Lists the closed agent tool groups in canonical display order for agent-file authoring.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsListToolCategoriesResult> listToolCategories() {
        return caller.invoke("agents.listToolCategories", java.util.Map.of(), AgentsListToolCategoriesResult.class);
    }

    /**
     * Renders agent Markdown without writing a file. Omitted tools allow all tools; an empty list allows none.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsGenerateFileContentResult> generateFileContent(AgentsGenerateFileContentParams params) {
        return caller.invoke("agents.generateFileContent", params, AgentsGenerateFileContentResult.class);
    }

    /**
     * Reads an agent Markdown file and returns its authored prompt, the body after the frontmatter. Fails when the file cannot be read or parsed.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsLoadFilePromptResult> loadFilePrompt(AgentsLoadFilePromptParams params) {
        return caller.invoke("agents.loadFilePrompt", params, AgentsLoadFilePromptResult.class);
    }

    /**
     * Parses supplied agent Markdown without file access or session state. Returns authored values, parser defaults, and warnings, or the complete validation error.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsParseMarkdownResult> parseMarkdown(AgentsParseMarkdownParams params) {
        return caller.invoke("agents.parseMarkdown", params, AgentsParseMarkdownResult.class);
    }

    /**
     * Creates an agent file in the project or user agent directory without replacing an existing file. Returns validation and filesystem errors as author-visible outcomes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsCreateFileResult> createFile(AgentsCreateFileParams params) {
        return caller.invoke("agents.createFile", params, AgentsCreateFileResult.class);
    }

    /**
     * Discovers custom agents across user, project, plugin, and remote sources.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsDiscoverResult> discover(AgentsDiscoverParams params) {
        return caller.invoke("agents.discover", params, AgentsDiscoverResult.class);
    }

    /**
     * Returns the canonical directories where a client may create custom agents that the runtime will recognize, including ones that do not exist yet. Project directories become active once created.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentsGetDiscoveryPathsResult> getDiscoveryPaths(AgentsGetDiscoveryPathsParams params) {
        return caller.invoke("agents.getDiscoveryPaths", params, AgentsGetDiscoveryPathsResult.class);
    }

    /**
     * Lists the agents this runtime ships, by name. A consumer separating shipped agents from ones the user or a plugin authored should compare against these names rather than against `AgentInfo.source`: an authored agent may carry the `builtin` source while not being one of these, and the runtime treats the two as separate questions. `disableableNames` is the subset a user may turn off, which a client needs to decide whether to offer a toggle. `yamlBasedNames` is the subset backed by a shipped YAML definition, which a client needs before asking the runtime to load one.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsGetBuiltinsResult> getBuiltins() {
        return caller.invoke("agents.getBuiltins", java.util.Map.of(), AgentsGetBuiltinsResult.class);
    }

    /**
     * Lists the shipped agents a client should offer right now, filtered by the feature flags it passes. `getBuiltins` names every agent the runtime knows about; some of those are gated, so a client rendering a picker wants this narrower list together with the description to show beside each name.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsGetAvailableBuiltinsResult> getAvailableBuiltins(AgentsGetAvailableBuiltinsParams params) {
        return caller.invoke("agents.getAvailableBuiltins", params, AgentsGetAvailableBuiltinsResult.class);
    }

    /**
     * Loads one shipped agent's YAML definition, for a client that needs what the agent declares rather than only its name. `getBuiltins` reports which names have a definition to load: a name outside its `yamlBasedNames` is special-cased in code and has none. The definition crosses as its own JSON rather than as contract-typed fields, because the runtime parses it with the agent schema's tolerant shape and re-typing it here would drop the keys that shape accepts and this one does not. The projected `__nativeCustomAgent` view the runtime derives is included, so a caller reading the declared model and a caller rendering the agent see the same definition.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsGetBuiltinDefinitionResult> getBuiltinDefinition(AgentsGetBuiltinDefinitionParams params) {
        return caller.invoke("agents.getBuiltinDefinition", params, AgentsGetBuiltinDefinitionResult.class);
    }

    /**
     * Projects one shipped agent the way a picker lists it, reading only the metadata at the head of the definition file and stopping before the prompt body. `getBuiltinDefinition` answers the whole definition instead, so a client listing every shipped agent should prefer this one: the cost of a listing grows with the number of agents, and the prompt body is the part a listing never shows. The two also differ in shape. This returns the projected custom agent on its own, whereas `getBuiltinDefinition` returns the authored definition with that projection nested under `__nativeCustomAgent`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsGetBuiltinListingDefinitionResult> getBuiltinListingDefinition(AgentsGetBuiltinListingDefinitionParams params) {
        return caller.invoke("agents.getBuiltinListingDefinition", params, AgentsGetBuiltinListingDefinitionResult.class);
    }

    /**
     * Resolves the model a custom agent asks for against the models actually available, and answers both the model to switch to and the warning a user should see when the agent's preference cannot be met. A custom agent may name several acceptable models in preference order, so the decision is a match rather than a lookup, and an agent whose preference is unavailable is a normal outcome that produces a warning rather than an error. A host must call this rather than pick the first available name itself, because the preference order and the wording of the warning are what keep one installation's agent selection the same as another's.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentsCustomAgentInitialModelDecisionResult> customAgentInitialModelDecision(AgentsCustomAgentInitialModelDecisionParams params) {
        return caller.invoke("agents.customAgentInitialModelDecision", params, AgentsCustomAgentInitialModelDecisionResult.class);
    }

}

/**
 * The models a custom agent asks for, and the models actually available.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsCustomAgentInitialModelDecisionParams(
    /** The agent's declared `model:` entry, serialized. A single name or an ordered list of acceptable names. */
    @JsonProperty("agentModelsJson") String agentModelsJson,
    /** The models available to this session, serialized in the shape the model list carries. */
    @JsonProperty("availableModelsJson") String availableModelsJson
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String agentModelsJson;
        private String availableModelsJson;

        /**
         * Sets the {@code agentModelsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder agentModelsJson(String value) {
            this.agentModelsJson = value;
            return this;
        }

        /**
         * Sets the {@code availableModelsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder availableModelsJson(String value) {
            this.availableModelsJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsCustomAgentInitialModelDecisionParams build() {
            return new AgentsCustomAgentInitialModelDecisionParams(WireJson.required(agentModelsJson, "agentModelsJson"), WireJson.required(availableModelsJson, "availableModelsJson"));
        }
    }
}

/**
 * The model to switch to, and the warning to show when the agent's preference could not be met.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsCustomAgentInitialModelDecisionResult(
    /** The first available model that matches the agent's preferences. Absent when none of the requested models is available. */
    @JsonProperty("targetModel") String targetModel,
    /** The reasoning effort attached to the selected model preference. Absent when that preference does not specify an effort. */
    @JsonProperty("reasoningEffort") String reasoningEffort,
    /** What to tell the user about an unmet preference. Absent when the preference was met. A warning with no `targetModel` means the agent's models are all unavailable. */
    @JsonProperty("warning") String warning
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String targetModel;
        private String reasoningEffort;
        private String warning;

        /**
         * Sets the {@code targetModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder targetModel(String value) {
            this.targetModel = value;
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
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warning(String value) {
            this.warning = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsCustomAgentInitialModelDecisionResult build() {
            return new AgentsCustomAgentInitialModelDecisionResult(targetModel, reasoningEffort, warning);
        }
    }
}

/**
 * The feature flags to evaluate shipped agents against.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AgentsGetAvailableBuiltinsParams.$NullableDeserializer.class)
record AgentsGetAvailableBuiltinsParams(
    /** Feature flag values keyed by name, evaluated with the runtime's truthiness rules. Omit or pass null for no flags. */
    @JsonProperty("featureFlags") Map<String, Object> featureFlags,
    /** Flag overrides keyed by name. A null entry uses the corresponding base flag; false explicitly disables it. Omit or pass null for no overrides. */
    @JsonProperty("overrides") Map<String, Object> overrides,
    /** The surface asking, which gates agents that only apply to one client. Omit or pass null to apply no client filter. */
    @JsonProperty("context") String context,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AgentsGetAvailableBuiltinsParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Map<String, Object> featureFlags;
        private boolean $presence0;
        private Map<String, Object> overrides;
        private boolean $presence1;
        private String context;
        private boolean $presence2;

        /**
         * Sets the {@code featureFlags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder featureFlags(Map<String, Object> value) {
            this.featureFlags = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code overrides} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder overrides(Map<String, Object> value) {
            this.overrides = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(String value) {
            this.context = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetAvailableBuiltinsParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && featureFlags == null) $explicitNulls.add("featureFlags");
            if ($presence1 && overrides == null) $explicitNulls.add("overrides");
            if ($presence2 && context == null) $explicitNulls.add("context");
            return new AgentsGetAvailableBuiltinsParams(featureFlags, overrides, context, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("featureFlags") && featureFlags == null) values.put("featureFlags", null);
        if ($explicitNulls.contains("overrides") && overrides == null) values.put("overrides", null);
        if ($explicitNulls.contains("context") && context == null) values.put("context", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AgentsGetAvailableBuiltinsParams> {
        @Override
        public AgentsGetAvailableBuiltinsParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AgentsGetAvailableBuiltinsParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "featureFlags", "overrides", "context");
            return new AgentsGetAvailableBuiltinsParams(WireJson.readProperty(context, tree, "featureFlags", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "overrides", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "context", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The shipped agents available under the requested flags.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsGetAvailableBuiltinsResult(
    /** Available shipped agents, in the runtime's own order. */
    @JsonProperty("agents") List<BuiltinAgentSummary> agents
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private List<BuiltinAgentSummary> agents;

        /**
         * Sets the {@code agents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder agents(List<BuiltinAgentSummary> value) {
            this.agents = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetAvailableBuiltinsResult build() {
            return new AgentsGetAvailableBuiltinsResult(WireJson.required(agents, "agents"));
        }
    }
}

/**
 * The shipped agent whose definition to load.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsGetBuiltinDefinitionParams(
    /** The agent name, which must be one of `getBuiltins`'s `yamlBasedNames`. A name outside that list is special-cased in code and has no definition, and is reported as an error rather than as an empty definition. */
    @JsonProperty("name") String name
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetBuiltinDefinitionParams build() {
            return new AgentsGetBuiltinDefinitionParams(WireJson.required(name, "name"));
        }
    }
}

/**
 * One shipped agent's definition.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsGetBuiltinDefinitionResult(
    /** The agent's definition, serialized as JSON. It carries the authored keys plus the runtime's projected `__nativeCustomAgent` view of the same agent. It is a string rather than an object because the runtime parses it with the agent schema's tolerant shape, which accepts keys this contract does not name. */
    @JsonProperty("definitionJson") String definitionJson
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String definitionJson;

        /**
         * Sets the {@code definitionJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder definitionJson(String value) {
            this.definitionJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetBuiltinDefinitionResult build() {
            return new AgentsGetBuiltinDefinitionResult(WireJson.required(definitionJson, "definitionJson"));
        }
    }
}

/**
 * The shipped agent whose listing entry to load.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsGetBuiltinListingDefinitionParams(
    /** The agent name, taken from `getAvailableBuiltins`. Unlike `getBuiltinDefinition`, the agent that `getBuiltins` reports as special-cased rather than YAML-based is answered here too, from its in-code definition. */
    @JsonProperty("name") String name
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetBuiltinListingDefinitionParams build() {
            return new AgentsGetBuiltinListingDefinitionParams(WireJson.required(name, "name"));
        }
    }
}

/**
 * One shipped agent, projected for a listing.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsGetBuiltinListingDefinitionResult(
    /** The agent projected as a custom agent, serialized as JSON. It is a string rather than an object for the same reason as `getBuiltinDefinition`: the runtime parses the underlying definition with the agent schema's tolerant shape, which accepts keys this contract does not name. */
    @JsonProperty("definitionJson") String definitionJson
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String definitionJson;

        /**
         * Sets the {@code definitionJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder definitionJson(String value) {
            this.definitionJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetBuiltinListingDefinitionResult build() {
            return new AgentsGetBuiltinListingDefinitionResult(WireJson.required(definitionJson, "definitionJson"));
        }
    }
}

/**
 * The agents this runtime ships, named so a consumer can tell them apart from authored ones.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsGetBuiltinsResult(
    /** Every agent name this runtime ships. */
    @JsonProperty("names") List<String> names,
    /** The subset of `names` a user is allowed to turn off. A shipped agent outside this list is always active and a client should not offer a toggle for it. */
    @JsonProperty("disableableNames") List<String> disableableNames,
    /** The subset of `names` defined by a shipped YAML definition. The remainder are special-cased in code and have no definition to load. */
    @JsonProperty("yamlBasedNames") List<String> yamlBasedNames
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private List<String> names;
        private List<String> disableableNames;
        private List<String> yamlBasedNames;

        /**
         * Sets the {@code names} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder names(List<String> value) {
            this.names = value;
            return this;
        }

        /**
         * Sets the {@code disableableNames} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder disableableNames(List<String> value) {
            this.disableableNames = value;
            return this;
        }

        /**
         * Sets the {@code yamlBasedNames} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder yamlBasedNames(List<String> value) {
            this.yamlBasedNames = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsGetBuiltinsResult build() {
            return new AgentsGetBuiltinsResult(WireJson.required(names, "names"), WireJson.required(disableableNames, "disableableNames"), WireJson.required(yamlBasedNames, "yamlBasedNames"));
        }
    }
}

/**
 * An agent Markdown file to read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsLoadFilePromptParams(
    /** Path of the agent Markdown file. */
    @JsonProperty("path") String path
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String path;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsLoadFilePromptParams build() {
            return new AgentsLoadFilePromptParams(WireJson.required(path, "path"));
        }
    }
}

/**
 * The authored prompt of an agent file.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsLoadFilePromptResult(
    /** The Markdown body after the frontmatter. */
    @JsonProperty("prompt") String prompt
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String prompt;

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsLoadFilePromptResult build() {
            return new AgentsLoadFilePromptResult(WireJson.required(prompt, "prompt"));
        }
    }
}

/**
 * Agent Markdown to validate without file access or session state.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentsParseMarkdownParams(
    /** The complete agent Markdown, including its frontmatter. */
    @JsonProperty("markdown") String markdown
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String markdown;

        /**
         * Sets the {@code markdown} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder markdown(String value) {
            this.markdown = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsParseMarkdownParams build() {
            return new AgentsParseMarkdownParams(WireJson.required(markdown, "markdown"));
        }
    }
}

/**
 * The parser outcome, including warnings or an accumulated validation error.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AgentsParseMarkdownResultSuccess.class, name = "success"),
    @JsonSubTypes.Type(value = AgentsParseMarkdownResultError.class, name = "error")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class AgentsParseMarkdownResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Parsing or MCP configuration materialization failed.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AgentsParseMarkdownResultError extends AgentsParseMarkdownResult {

    @JsonProperty("kind")
    private final String kind = "error";

    @Override
    public String getKind() { return kind; }

    /** Empty on failure, matching the parser's legacy result. */
    @JsonProperty("warnings")
    private List<String> warnings;

    /** The complete error message, including all validation issues. */
    @JsonProperty("message")
    private String message;

    public List<String> getWarnings() { return warnings; }
    public void setWarnings(List<String> warnings) { this.warnings = warnings; }

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }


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
        private List<String> warnings;
        private String message;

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
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsParseMarkdownResultError build() {
            AgentsParseMarkdownResultError instance = new AgentsParseMarkdownResultError();
            instance.setWarnings(WireJson.required(warnings, "warnings"));
            instance.setMessage(WireJson.required(message, "message"));
            return instance;
        }
    }
}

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
            AgentsParseMarkdownResultSuccess instance = new AgentsParseMarkdownResultSuccess();
            instance.setAgent(WireJson.required(agent, "agent"));
            instance.setWarnings(WireJson.required(warnings, "warnings"));
            return instance;
        }
    }
}

/**
 * A shipped agent, named and described.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record BuiltinAgentSummary(
    /** The agent name, as it appears in `getBuiltins`. */
    @JsonProperty("name") String name,
    /** One-line description of what the agent does. */
    @JsonProperty("description") String description
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String description;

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public BuiltinAgentSummary build() {
            return new BuiltinAgentSummary(WireJson.required(name, "name"), WireJson.required(description, "description"));
        }
    }
}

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
     * Returns a named builder as an alternative to the implicit positional constructor.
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
            return new ParsedAgentMarkdown(WireJson.required(name, "name"), WireJson.required(displayName, "displayName"), WireJson.required(description, "description"),
                    WireJson.required(tools, "tools"), WireJson.required(prompt, "prompt"), mcpServers, WireJson.required(disableModelInvocation, "disableModelInvocation"),
                    WireJson.required(userInvocable, "userInvocable"), model, models, modelPolicy, reasoningEffort, gitHub, skills, deferredToolLoading, strictToolsList, includeCustomInstructions,
                    hooks);
        }
    }
}

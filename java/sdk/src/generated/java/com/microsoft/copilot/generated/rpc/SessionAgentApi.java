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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code agent} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionAgentApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionAgentApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Lists agents available to the session. Defaults to custom agents only; pass includeBuiltInAgents to include the effective built-in agents.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionAgentListResult> list() {
        return list(null);
    }

    /**
     * Lists agents available to the session. Defaults to custom agents only; pass includeBuiltInAgents to include the effective built-in agents.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionAgentListResult> list(SessionAgentListParams params) {
        return caller.invoke("session.agent.list", RpcMapper.optionalSessionParams(params, this.sessionId), SessionAgentListResult.class);
    }

    /**
     * Reads the session's already loaded custom-agent definitions and its selected custom-agent definition without running discovery, plugin admission, or publishing events. Applies the agents lockdown filter to both and preserves session order. Returns session-provided agents while the discovery cache is empty.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentAvailableSnapshotResult> getAvailableSnapshot() {
        return caller.invoke("session.agent.getAvailableSnapshot", java.util.Map.of("sessionId", this.sessionId), AgentAvailableSnapshotResult.class);
    }

    /**
     * Sets an in-memory authored prompt override for an available agent. For built-in agents, this replaces only the static base prompt while preserving runtime-owned dynamic prompt composition and behavior. The special `general-purpose` agent is not overrideable. Overrides are not persisted; resumed and forked sessions start without them, so the host must re-apply them.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> setPrompt(SessionAgentSetPromptParams params) {
        return caller.invoke("session.agent.setPrompt", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Fetches the authored prompt of a remote custom agent with the session's credentials. Session prompt overrides do not apply. The result omits the prompt when the service does not find the agent.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentFetchRemotePromptResult> fetchRemotePrompt(SessionAgentFetchRemotePromptParams params) {
        return caller.invoke("session.agent.fetchRemotePrompt", RpcMapper.sessionParams(params, this.sessionId), AgentFetchRemotePromptResult.class);
    }

    /**
     * Gets the currently selected custom agent for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionAgentGetCurrentResult> getCurrent() {
        return caller.invoke("session.agent.getCurrent", java.util.Map.of("sessionId", this.sessionId), SessionAgentGetCurrentResult.class);
    }

    /**
     * Selects a custom agent for subsequent turns in the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionAgentSelectResult> select(SessionAgentSelectParams params) {
        return caller.invoke("session.agent.select", RpcMapper.sessionParams(params, this.sessionId), SessionAgentSelectResult.class);
    }

    /**
     * Clears the selected custom agent and returns the session to the default agent.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> deselect() {
        return caller.invoke("session.agent.deselect", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Reloads custom agent definitions and returns the refreshed list.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionAgentReloadResult> reload() {
        return caller.invoke("session.agent.reload", java.util.Map.of("sessionId", this.sessionId), SessionAgentReloadResult.class);
    }

    /**
     * Accepts one custom-agent metadata attempt using an ephemeral child of the bound session. Preserves its provider and renewable credential owner, selects the existing generation model, suppresses tools and subagent hooks, and limits generation to one turn. The accepting connection owns the attempt until result consumption, cancellation, or session closure.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentMetadataGeneration> startMetadataGeneration(SessionAgentStartMetadataGenerationParams params) {
        return caller.invoke("session.agent.startMetadataGeneration", RpcMapper.sessionParams(params, this.sessionId), AgentMetadataGeneration.class);
    }

    /**
     * Waits for the accepted metadata execution, then consumes its result. The existing child owner retains asynchronous teardown. Only the accepting connection and session incarnation may consume the result, once.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentMetadataGenerationResult> getMetadataGenerationResult(SessionAgentGetMetadataGenerationResultParams params) {
        return caller.invoke("session.agent.getMetadataGenerationResult", RpcMapper.sessionParams(params, this.sessionId), AgentMetadataGenerationResult.class);
    }

    /**
     * Cancels an accepted metadata attempt and joins its execution worker. The existing child owner retains asynchronous teardown. Cancellation works before or after a result wait starts, and releases a completed but unconsumed result. Only the accepting connection and session incarnation may cancel the attempt.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> cancelMetadataGeneration(SessionAgentCancelMetadataGenerationParams params) {
        return caller.invoke("session.agent.cancelMetadataGeneration", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

}

/**
 * Already loaded and selected custom-agent definitions without discovery, plugin admission, or events.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AgentAvailableSnapshotResult.$NullableDeserializer.class)
record AgentAvailableSnapshotResult(
    /** Available custom-agent definitions in session order, after the agents lockdown filter. Each record keeps the runtime-owned definition fields, including `hasPromptCallback` and `hasBuildSystemPrompt` markers for host-registered callbacks. */
    @JsonProperty("agents") List<Object> agents,
    /** Selected custom-agent definition record as the session stores it, with the same callback markers. Omitted when no custom agent is selected, or when the agents lockdown blocks the selected agent. */
    @JsonProperty("selectedAgent") Object selectedAgent,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AgentAvailableSnapshotResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private List<Object> agents;
        private Object selectedAgent;
        private boolean $presence1;

        /**
         * Sets the {@code agents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agents(List<Object> value) {
            this.agents = value;
            return this;
        }

        /**
         * Sets the {@code selectedAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder selectedAgent(Object value) {
            this.selectedAgent = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentAvailableSnapshotResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && selectedAgent == null) $explicitNulls.add("selectedAgent");
            return new AgentAvailableSnapshotResult(WireJson.required(agents, "agents"), selectedAgent, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("selectedAgent") && selectedAgent == null) values.put("selectedAgent", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AgentAvailableSnapshotResult> {
        @Override
        public AgentAvailableSnapshotResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AgentAvailableSnapshotResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "selectedAgent");
            return new AgentAvailableSnapshotResult(WireJson.readProperty(context, tree, "agents", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), WireJson.readProperty(context, tree, "selectedAgent", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The authored prompt of a remote custom agent.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AgentFetchRemotePromptResult.$NullableDeserializer.class)
record AgentFetchRemotePromptResult(
    /** Authored prompt text. Omitted when the service does not find the agent. */
    @JsonProperty("prompt") String prompt,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AgentFetchRemotePromptResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String prompt;
        private boolean $presence0;

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentFetchRemotePromptResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && prompt == null) $explicitNulls.add("prompt");
            return new AgentFetchRemotePromptResult(prompt, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("prompt") && prompt == null) values.put("prompt", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AgentFetchRemotePromptResult> {
        @Override
        public AgentFetchRemotePromptResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AgentFetchRemotePromptResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "prompt");
            return new AgentFetchRemotePromptResult(WireJson.readProperty(context, tree, "prompt", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Validated metadata for a custom agent.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentGeneratedMetadata(
    /** The nonempty agent name. */
    @JsonProperty("name") String name,
    /** The nonempty agent description. */
    @JsonProperty("description") String description,
    /** The nonempty agent instructions. */
    @JsonProperty("instructions") String instructions
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String name;
        private String description;
        private String instructions;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        @com.microsoft.copilot.CopilotExperimental
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code instructions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder instructions(String value) {
            this.instructions = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentGeneratedMetadata build() {
            return new AgentGeneratedMetadata(WireJson.required(name, "name"), WireJson.required(description, "description"), WireJson.required(instructions, "instructions"));
        }
    }
}

/**
 * A metadata attempt owned by the accepting connection and session incarnation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentMetadataGeneration(
    /** The runtime-generated attempt identifier. */
    @JsonProperty("generationId") String generationId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String generationId;

        /**
         * Sets the {@code generationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generationId(String value) {
            this.generationId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentMetadataGeneration build() {
            return new AgentMetadataGeneration(WireJson.required(generationId, "generationId"));
        }
    }
}

/**
 * The validated metadata or the existing model-generation error.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AgentMetadataGenerationResultSuccess.class, name = "success"),
    @JsonSubTypes.Type(value = AgentMetadataGenerationResultError.class, name = "error")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class AgentMetadataGenerationResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Generation failed or was cancelled.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AgentMetadataGenerationResultError extends AgentMetadataGenerationResult {

    @JsonProperty("kind")
    private final String kind = "error";

    @Override
    public String getKind() { return kind; }

    /** The error message to display to the author. */
    @JsonProperty("message")
    private String message;

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }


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
        private String message;

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        public AgentMetadataGenerationResultError build() {
            AgentMetadataGenerationResultError instance = new AgentMetadataGenerationResultError();
            instance.setMessage(WireJson.required(message, "message"));
            return instance;
        }
    }
}

/**
 * The model returned valid metadata.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AgentMetadataGenerationResultSuccess extends AgentMetadataGenerationResult {

    @JsonProperty("kind")
    private final String kind = "success";

    @Override
    public String getKind() { return kind; }

    /** The validated agent metadata. */
    @JsonProperty("agent")
    private AgentGeneratedMetadata agent;

    public AgentGeneratedMetadata getAgent() { return agent; }
    public void setAgent(AgentGeneratedMetadata agent) { this.agent = agent; }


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
        private AgentGeneratedMetadata agent;

        /**
         * Sets the {@code agent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agent(AgentGeneratedMetadata value) {
            this.agent = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentMetadataGenerationResultSuccess build() {
            AgentMetadataGenerationResultSuccess instance = new AgentMetadataGenerationResultSuccess();
            instance.setAgent(WireJson.required(agent, "agent"));
            return instance;
        }
    }
}

/**
 * Identifies an accepted metadata attempt for result consumption or cancellation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionAgentCancelMetadataGenerationParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The runtime-generated attempt identifier. */
    @JsonProperty("generationId") String generationId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String generationId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code generationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generationId(String value) {
            this.generationId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionAgentCancelMetadataGenerationParams build() {
            return new SessionAgentCancelMetadataGenerationParams(sessionId, WireJson.required(generationId, "generationId"));
        }
    }
}

/**
 * Repository and name of a remote custom agent whose authored prompt to fetch.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionAgentFetchRemotePromptParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Owner of the repository that defines the remote agent. */
    @JsonProperty("repoOwner") String repoOwner,
    /** Name of the repository that defines the remote agent. */
    @JsonProperty("repoName") String repoName,
    /** Name of the remote agent. */
    @JsonProperty("agentName") String agentName
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String repoOwner;
        private String repoName;
        private String agentName;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code repoOwner} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repoOwner(String value) {
            this.repoOwner = value;
            return this;
        }

        /**
         * Sets the {@code repoName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repoName(String value) {
            this.repoName = value;
            return this;
        }

        /**
         * Sets the {@code agentName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentName(String value) {
            this.agentName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionAgentFetchRemotePromptParams build() {
            return new SessionAgentFetchRemotePromptParams(sessionId, WireJson.required(repoOwner, "repoOwner"), WireJson.required(repoName, "repoName"), WireJson.required(agentName, "agentName"));
        }
    }
}

/**
 * Identifies an accepted metadata attempt for result consumption or cancellation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionAgentGetMetadataGenerationResultParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The runtime-generated attempt identifier. */
    @JsonProperty("generationId") String generationId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String generationId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code generationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generationId(String value) {
            this.generationId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionAgentGetMetadataGenerationResultParams build() {
            return new SessionAgentGetMetadataGenerationResultParams(sessionId, WireJson.required(generationId, "generationId"));
        }
    }
}

/**
 * Accepts one metadata attempt under the bound session's model, provider, and renewable credential owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionAgentStartMetadataGenerationParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The user's description of the agent to create. */
    @JsonProperty("description") String description,
    /** The displayed models. Omission uses the session cache; an empty list remains empty before BYOK models are merged. */
    @JsonProperty("availableModels") List<AgentMetadataModel> availableModels
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String description;
        private List<AgentMetadataModel> availableModels;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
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
         * Sets the {@code availableModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder availableModels(List<AgentMetadataModel> value) {
            this.availableModels = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionAgentStartMetadataGenerationParams build() {
            return new SessionAgentStartMetadataGenerationParams(sessionId, WireJson.required(description, "description"), availableModels);
        }
    }
}

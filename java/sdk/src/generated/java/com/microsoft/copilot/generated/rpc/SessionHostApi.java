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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code host} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionHostApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionHostApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Updates transient callback and queue controls owned by the original private embedding host. Foreign and extension connections cannot update these controls.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostUpdateControlsResult> updateControls(SessionHostUpdateControlsParams params) {
        return caller.invoke("session.host.updateControls", RpcMapper.sessionParams(params, this.sessionId), HostUpdateControlsResult.class);
    }

    /**
     * Returns the callback file sinks currently stored for the session. The original host reads them to configure its trajectory and events-log writers.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostCallbackFileSinksResult> getCallbackFileSinks() {
        return caller.invoke("session.host.getCallbackFileSinks", java.util.Map.of("sessionId", this.sessionId), HostCallbackFileSinksResult.class);
    }

    /**
     * Waits until this canonical session generation starts disposal or this original host attachment closes. The original host uses this subscription to release its SDK handles and callback channels.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> watchClose() {
        return caller.invoke("session.host.watchClose", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

}

/**
 * Callback file sinks currently stored for the session.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostCallbackFileSinksResult(
    /** Trajectory output file, when one is set. */
    @JsonProperty("trajectoryFile") String trajectoryFile,
    /** Session events log directory override, when one is set. */
    @JsonProperty("eventsLogDirectory") String eventsLogDirectory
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
        private String trajectoryFile;
        private String eventsLogDirectory;

        /**
         * Sets the {@code trajectoryFile} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder trajectoryFile(String value) {
            this.trajectoryFile = value;
            return this;
        }

        /**
         * Sets the {@code eventsLogDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eventsLogDirectory(String value) {
            this.eventsLogDirectory = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostCallbackFileSinksResult build() {
            return new HostCallbackFileSinksResult(trajectoryFile, eventsLogDirectory);
        }
    }
}

/**
 * Queue scheduling work released by a host control update.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostUpdateControlsResult(
    /** Whether the update released queued work for processing. */
    @JsonProperty("scheduleProcessQueue") Boolean scheduleProcessQueue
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
        private Boolean scheduleProcessQueue;

        /**
         * Sets the {@code scheduleProcessQueue} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder scheduleProcessQueue(Boolean value) {
            this.scheduleProcessQueue = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostUpdateControlsResult build() {
            return new HostUpdateControlsResult(WireJson.required(scheduleProcessQueue, "scheduleProcessQueue"));
        }
    }
}

/**
 * Transient controls owned by the original embedding host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionHostUpdateControlsParams.$NullableDeserializer.class)
record SessionHostUpdateControlsParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Whether the original host currently shows this session's shell password prompts. */
    @JsonProperty("shellAuthenticationPromptsShown") Boolean shellAuthenticationPromptsShown,
    /** Whether the original host supplies the plan-approval callback. */
    @JsonProperty("exitPlanModeCallbackEnabled") Boolean exitPlanModeCallbackEnabled,
    /** Whether managed-policy reconciliation pauses queued prompt processing. */
    @JsonProperty("managedPolicyQueueDrainPaused") Boolean managedPolicyQueueDrainPaused,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionHostUpdateControlsParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private Boolean shellAuthenticationPromptsShown;
        private boolean $presence1;
        private Boolean exitPlanModeCallbackEnabled;
        private boolean $presence2;
        private Boolean managedPolicyQueueDrainPaused;
        private boolean $presence3;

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
         * Sets the {@code shellAuthenticationPromptsShown} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder shellAuthenticationPromptsShown(Boolean value) {
            this.shellAuthenticationPromptsShown = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code exitPlanModeCallbackEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder exitPlanModeCallbackEnabled(Boolean value) {
            this.exitPlanModeCallbackEnabled = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code managedPolicyQueueDrainPaused} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedPolicyQueueDrainPaused(Boolean value) {
            this.managedPolicyQueueDrainPaused = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionHostUpdateControlsParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && shellAuthenticationPromptsShown == null) $explicitNulls.add("shellAuthenticationPromptsShown");
            if ($presence2 && exitPlanModeCallbackEnabled == null) $explicitNulls.add("exitPlanModeCallbackEnabled");
            if ($presence3 && managedPolicyQueueDrainPaused == null) $explicitNulls.add("managedPolicyQueueDrainPaused");
            return new SessionHostUpdateControlsParams(sessionId, shellAuthenticationPromptsShown, exitPlanModeCallbackEnabled, managedPolicyQueueDrainPaused, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("shellAuthenticationPromptsShown") && shellAuthenticationPromptsShown == null) values.put("shellAuthenticationPromptsShown", null);
        if ($explicitNulls.contains("exitPlanModeCallbackEnabled") && exitPlanModeCallbackEnabled == null) values.put("exitPlanModeCallbackEnabled", null);
        if ($explicitNulls.contains("managedPolicyQueueDrainPaused") && managedPolicyQueueDrainPaused == null) values.put("managedPolicyQueueDrainPaused", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionHostUpdateControlsParams> {
        @Override
        public SessionHostUpdateControlsParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionHostUpdateControlsParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "shellAuthenticationPromptsShown", "exitPlanModeCallbackEnabled", "managedPolicyQueueDrainPaused");
            return new SessionHostUpdateControlsParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "shellAuthenticationPromptsShown", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "exitPlanModeCallbackEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "managedPolicyQueueDrainPaused", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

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
 * API methods for the {@code schedule} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionScheduleApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionScheduleApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Lists the session's currently active scheduled prompts.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionScheduleListResult> list() {
        return caller.invoke("session.schedule.list", java.util.Map.of("sessionId", this.sessionId), SessionScheduleListResult.class);
    }

    /**
     * Hydrates the native schedule registry from persisted session events.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> hydrate() {
        return caller.invoke("session.schedule.hydrate", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Reports whether the session has an active self-paced scheduled prompt.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ScheduleHasSelfPacedResult> hasSelfPaced() {
        return caller.invoke("session.schedule.hasSelfPaced", java.util.Map.of("sessionId", this.sessionId), ScheduleHasSelfPacedResult.class);
    }

    /**
     * Registers a relative-interval scheduled prompt.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ScheduleAddResult> add(SessionScheduleAddParams params) {
        return caller.invoke("session.schedule.add", RpcMapper.sessionParams(params, this.sessionId), ScheduleAddResult.class);
    }

    /**
     * Registers a recurring cron scheduled prompt.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ScheduleAddResult> addCron(SessionScheduleAddCronParams params) {
        return caller.invoke("session.schedule.addCron", RpcMapper.sessionParams(params, this.sessionId), ScheduleAddResult.class);
    }

    /**
     * Registers an absolute-time scheduled prompt.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ScheduleAddResult> addAt(SessionScheduleAddAtParams params) {
        return caller.invoke("session.schedule.addAt", RpcMapper.sessionParams(params, this.sessionId), ScheduleAddResult.class);
    }

    /**
     * Registers a self-paced scheduled prompt.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ScheduleAddResult> addSelfPaced(SessionScheduleAddSelfPacedParams params) {
        return caller.invoke("session.schedule.addSelfPaced", RpcMapper.sessionParams(params, this.sessionId), ScheduleAddResult.class);
    }

    /**
     * Re-arms an active self-paced scheduled prompt.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ScheduleAddResult> rearmSelfPaced(SessionScheduleRearmSelfPacedParams params) {
        return caller.invoke("session.schedule.rearmSelfPaced", RpcMapper.sessionParams(params, this.sessionId), ScheduleAddResult.class);
    }

    /**
     * Removes a scheduled prompt by id.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionScheduleStopResult> stop(SessionScheduleStopParams params) {
        return caller.invoke("session.schedule.stop", RpcMapper.sessionParams(params, this.sessionId), SessionScheduleStopResult.class);
    }

}

/**
 * Result of registering or re-arming a scheduled prompt.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ScheduleAddResult(
    /** The registered or updated schedule entry. */
    @JsonProperty("entry") ScheduleEntry entry,
    /** User-facing validation error, when registration failed. */
    @JsonProperty("error") String error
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
        private ScheduleEntry entry;
        private String error;

        /**
         * Sets the {@code entry} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder entry(ScheduleEntry value) {
            this.entry = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ScheduleAddResult build() {
            return new ScheduleAddResult(entry, error);
        }
    }
}

/**
 * Whether the session currently has an active self-paced schedule.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ScheduleHasSelfPacedResult(
    /** True when at least one active schedule is self-paced. */
    @JsonProperty("hasSelfPaced") Boolean hasSelfPaced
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
        private Boolean hasSelfPaced;

        /**
         * Sets the {@code hasSelfPaced} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasSelfPaced(Boolean value) {
            this.hasSelfPaced = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ScheduleHasSelfPacedResult build() {
            return new ScheduleHasSelfPacedResult(WireJson.required(hasSelfPaced, "hasSelfPaced"));
        }
    }
}

/**
 * Register an absolute-time scheduled prompt.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionScheduleAddAtParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Epoch milliseconds when the prompt should fire. */
    @JsonProperty("at") Long at,
    /** Prompt text to enqueue when the schedule fires. */
    @JsonProperty("prompt") String prompt,
    /** Whether the schedule should re-arm after each tick. Defaults to false. */
    @JsonProperty("recurring") Boolean recurring,
    /** Optional display-only prompt label. */
    @JsonProperty("displayPrompt") String displayPrompt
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
        private Long at;
        private String prompt;
        private Boolean recurring;
        private String displayPrompt;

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
         * Sets the {@code at} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder at(Long value) {
            this.at = value;
            return this;
        }

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code recurring} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder recurring(Boolean value) {
            this.recurring = value;
            return this;
        }

        /**
         * Sets the {@code displayPrompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayPrompt(String value) {
            this.displayPrompt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionScheduleAddAtParams build() {
            return new SessionScheduleAddAtParams(sessionId, WireJson.required(at, "at"), WireJson.required(prompt, "prompt"), recurring, displayPrompt);
        }
    }
}

/**
 * Register a cron scheduled prompt.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionScheduleAddCronParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** 5-field cron expression. */
    @JsonProperty("cron") String cron,
    /** Prompt text to enqueue when the schedule fires. */
    @JsonProperty("prompt") String prompt,
    /** Whether the schedule should re-arm after each tick. Defaults to true. */
    @JsonProperty("recurring") Boolean recurring,
    /** Optional display-only prompt label. */
    @JsonProperty("displayPrompt") String displayPrompt,
    /** IANA timezone for evaluating the cron expression. */
    @JsonProperty("tz") String tz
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
        private String cron;
        private String prompt;
        private Boolean recurring;
        private String displayPrompt;
        private String tz;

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
         * Sets the {@code cron} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cron(String value) {
            this.cron = value;
            return this;
        }

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code recurring} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder recurring(Boolean value) {
            this.recurring = value;
            return this;
        }

        /**
         * Sets the {@code displayPrompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayPrompt(String value) {
            this.displayPrompt = value;
            return this;
        }

        /**
         * Sets the {@code tz} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder tz(String value) {
            this.tz = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionScheduleAddCronParams build() {
            return new SessionScheduleAddCronParams(sessionId, WireJson.required(cron, "cron"), WireJson.required(prompt, "prompt"), recurring, displayPrompt, tz);
        }
    }
}

/**
 * Register a relative-interval scheduled prompt.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionScheduleAddParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Human-readable interval such as `30s`, `5m`, or `2h`. */
    @JsonProperty("interval") String interval,
    /** Prompt text to enqueue when the schedule fires. */
    @JsonProperty("prompt") String prompt,
    /** Whether the schedule should re-arm after each tick. Defaults to true. */
    @JsonProperty("recurring") Boolean recurring,
    /** Optional display-only prompt label. */
    @JsonProperty("displayPrompt") String displayPrompt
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
        private String interval;
        private String prompt;
        private Boolean recurring;
        private String displayPrompt;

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
         * Sets the {@code interval} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder interval(String value) {
            this.interval = value;
            return this;
        }

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code recurring} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder recurring(Boolean value) {
            this.recurring = value;
            return this;
        }

        /**
         * Sets the {@code displayPrompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayPrompt(String value) {
            this.displayPrompt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionScheduleAddParams build() {
            return new SessionScheduleAddParams(sessionId, WireJson.required(interval, "interval"), WireJson.required(prompt, "prompt"), recurring, displayPrompt);
        }
    }
}

/**
 * Register a self-paced scheduled prompt.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionScheduleAddSelfPacedParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Prompt text to enqueue when the schedule fires. */
    @JsonProperty("prompt") String prompt,
    /** Optional display-only prompt label. */
    @JsonProperty("displayPrompt") String displayPrompt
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
        private String prompt;
        private String displayPrompt;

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
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code displayPrompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayPrompt(String value) {
            this.displayPrompt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionScheduleAddSelfPacedParams build() {
            return new SessionScheduleAddSelfPacedParams(sessionId, WireJson.required(prompt, "prompt"), displayPrompt);
        }
    }
}

/**
 * Re-arm a self-paced scheduled prompt.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionScheduleRearmSelfPacedParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Id of the self-paced scheduled prompt. */
    @JsonProperty("id") Long id,
    /** Epoch milliseconds when the prompt should next fire. */
    @JsonProperty("at") Long at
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
        private Long id;
        private Long at;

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
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(Long value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code at} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder at(Long value) {
            this.at = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionScheduleRearmSelfPacedParams build() {
            return new SessionScheduleRearmSelfPacedParams(sessionId, WireJson.required(id, "id"), WireJson.required(at, "at"));
        }
    }
}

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
import java.time.OffsetDateTime;

/**
 * Session event "session.resume". Session resume metadata including current context and event count
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionResumeEvent extends SessionEvent {

    @Override
    public String getType() { return "session.resume"; }

    @JsonProperty("data")
    private SessionResumeEventData data;

    public SessionResumeEventData getData() { return data; }
    public void setData(SessionResumeEventData data) { this.data = data; }

    /** Data payload for {@link SessionResumeEvent}. */
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    @com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionResumeEventData.$NullableDeserializer.class)
    public record SessionResumeEventData(
        /** Default maximum logical model turns per request, when changed on resume. */
        @JsonProperty("maxToolTurns") Long maxToolTurns,
        /** Credential-free effective model routing policy restored on cold resume. */
        @JsonProperty("providerRouting") Object providerRouting,
        /** ISO 8601 timestamp when the session was resumed */
        @JsonProperty("resumeTime") OffsetDateTime resumeTime,
        /** Total number of persisted events in the session at the time of resume */
        @JsonProperty("eventCount") Long eventCount,
        /** On-disk byte size of the session's persisted events.jsonl file at resume time; omitted when the file does not exist or cannot be stat'd */
        @JsonProperty("eventsFileSizeBytes") Long eventsFileSizeBytes,
        /** Model currently selected at resume time */
        @JsonProperty("selectedModel") String selectedModel,
        /** Provider of selectedModel at resume time, when explicitly selected. */
        @JsonProperty("providerId") String providerId,
        /** Reasoning effort level used for model calls, if applicable (e.g. "none", "low", "medium", "high", "xhigh", "max") */
        @JsonProperty("reasoningEffort") String reasoningEffort,
        /** Model that owns effort embedded in an authored model selection. Omitted for independent reasoning-effort overrides and legacy events. */
        @JsonProperty("reasoningEffortModel") String reasoningEffortModel,
        /** True when the reasoning effort is a managed-policy default bound to reasoningEffortModel. Omitted for agent-authored, user-authored, independent, and legacy effort. */
        @JsonProperty("reasoningEffortManaged") Boolean reasoningEffortManaged,
        /** Reasoning summary mode used for model calls, if applicable (e.g. "none", "concise", "detailed") */
        @JsonProperty("reasoningSummary") ReasoningSummary reasoningSummary,
        /** Output verbosity level used for model calls, if applicable (e.g. "low", "medium", "high") */
        @JsonProperty("verbosity") Verbosity verbosity,
        /** Service tier preference in effect at resume time. Omitted when no preference is set or in older session histories. */
        @CopilotExperimental
        @JsonProperty("serviceTier") ServiceTierOptions serviceTier,
        /** Context tier currently selected at resume time; null when no tier is active */
        @JsonProperty("contextTier") ContextTier contextTier,
        /** True when contextTier is a managed-policy default. Omitted for user-authored and legacy values. */
        @JsonProperty("contextTierManaged") Boolean contextTierManaged,
        /** Auto routing preference active at resume time */
        @JsonProperty("autoTier") AutoTier autoTier,
        /** True when autoTier is a managed-policy default. Omitted for user-authored and legacy values. */
        @JsonProperty("autoTierManaged") Boolean autoTierManaged,
        /** Session limits currently configured at resume time; null when no limits are active */
        @JsonProperty("sessionLimits") SessionLimitsConfig sessionLimits,
        /** Updated working directory and git context at resume time */
        @JsonProperty("context") WorkingDirectoryContext context,
        /** Whether the session was already in use by another client at resume time */
        @JsonProperty("alreadyInUse") Boolean alreadyInUse,
        /** True when this resume passively joined a session that already had live work running in the runtime - an agent turn, a native queue run, a queued resume continuation, or an in-flight send (for example, an extension joining a session another client was actively driving). False (or omitted) when the session had no live work or when the resume explicitly abandoned pending work, including cold resumes and suspended sessions that remain resident in memory. */
        @JsonProperty("sessionWasActive") Boolean sessionWasActive,
        /** Whether this session supports remote steering via GitHub */
        @JsonProperty("remoteSteerable") Boolean remoteSteerable,
        /** When true, tool calls and permission requests left in flight by the previous session lifetime remain pending after resume and the agentic loop awaits their results. User sends are queued behind the pending work until all such requests reach a terminal state. When false or omitted, pending work is normally marked as interrupted unless the resume passively joined live work owned by another client; sessionWasActive distinguishes that case. */
        @JsonProperty("continuePendingWork") Boolean continuePendingWork,
        /** Whether this resume kept the reasoning that Copilot's Responses API produced on earlier assistant messages in the history it replays. Replaying this event later reapplies the same choice, so the history is rebuilt as it was sent. Omitted for a resume that joined live work, and by resumes recorded before this field existed, which removed that reasoning. */
        @JsonProperty("responsesReasoningKept") Boolean responsesReasoningKept,
        /** True when the COPILOT_STRIP_REASONING_ON_RESUME environment override, rather than the runtime's default for this session, decided responsesReasoningKept. Omitted otherwise. */
        @JsonProperty("responsesReasoningOverridden") Boolean responsesReasoningOverridden,
        @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionResumeEventData { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
            private Long maxToolTurns;
            private Object providerRouting;
            private OffsetDateTime resumeTime;
            private Long eventCount;
            private Long eventsFileSizeBytes;
            private String selectedModel;
            private String providerId;
            private String reasoningEffort;
            private String reasoningEffortModel;
            private Boolean reasoningEffortManaged;
            private ReasoningSummary reasoningSummary;
            private Verbosity verbosity;
            private ServiceTierOptions serviceTier;
            private ContextTier contextTier;
            private Boolean contextTierManaged;
            private AutoTier autoTier;
            private Boolean autoTierManaged;
            private SessionLimitsConfig sessionLimits;
            private WorkingDirectoryContext context;
            private Boolean alreadyInUse;
            private Boolean sessionWasActive;
            private Boolean remoteSteerable;
            private Boolean continuePendingWork;
            private Boolean responsesReasoningKept;
            private Boolean responsesReasoningOverridden;

            /**
             * Sets the {@code maxToolTurns} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder maxToolTurns(Long value) {
                this.maxToolTurns = value;
                return this;
            }

            /**
             * Sets the {@code providerRouting} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder providerRouting(Object value) {
                this.providerRouting = WireJson.trackNull(this.$explicitNulls, "providerRouting", value);
                return this;
            }

            /**
             * Sets the {@code resumeTime} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder resumeTime(OffsetDateTime value) {
                this.resumeTime = value;
                return this;
            }

            /**
             * Sets the {@code eventCount} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder eventCount(Long value) {
                this.eventCount = value;
                return this;
            }

            /**
             * Sets the {@code eventsFileSizeBytes} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder eventsFileSizeBytes(Long value) {
                this.eventsFileSizeBytes = value;
                return this;
            }

            /**
             * Sets the {@code selectedModel} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder selectedModel(String value) {
                this.selectedModel = value;
                return this;
            }

            /**
             * Sets the {@code providerId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder providerId(String value) {
                this.providerId = value;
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
             * Sets the {@code reasoningEffortModel} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder reasoningEffortModel(String value) {
                this.reasoningEffortModel = value;
                return this;
            }

            /**
             * Sets the {@code reasoningEffortManaged} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder reasoningEffortManaged(Boolean value) {
                this.reasoningEffortManaged = value;
                return this;
            }

            /**
             * Sets the {@code reasoningSummary} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder reasoningSummary(ReasoningSummary value) {
                this.reasoningSummary = value;
                return this;
            }

            /**
             * Sets the {@code verbosity} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder verbosity(Verbosity value) {
                this.verbosity = value;
                return this;
            }

            /**
             * Sets the {@code serviceTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder serviceTier(ServiceTierOptions value) {
                this.serviceTier = value;
                return this;
            }

            /**
             * Sets the {@code contextTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder contextTier(ContextTier value) {
                this.contextTier = WireJson.trackNull(this.$explicitNulls, "contextTier", value);
                return this;
            }

            /**
             * Sets the {@code contextTierManaged} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder contextTierManaged(Boolean value) {
                this.contextTierManaged = value;
                return this;
            }

            /**
             * Sets the {@code autoTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder autoTier(AutoTier value) {
                this.autoTier = value;
                return this;
            }

            /**
             * Sets the {@code autoTierManaged} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder autoTierManaged(Boolean value) {
                this.autoTierManaged = value;
                return this;
            }

            /**
             * Sets the {@code sessionLimits} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder sessionLimits(SessionLimitsConfig value) {
                this.sessionLimits = WireJson.trackNull(this.$explicitNulls, "sessionLimits", value);
                return this;
            }

            /**
             * Sets the {@code context} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder context(WorkingDirectoryContext value) {
                this.context = value;
                return this;
            }

            /**
             * Sets the {@code alreadyInUse} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder alreadyInUse(Boolean value) {
                this.alreadyInUse = value;
                return this;
            }

            /**
             * Sets the {@code sessionWasActive} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder sessionWasActive(Boolean value) {
                this.sessionWasActive = value;
                return this;
            }

            /**
             * Sets the {@code remoteSteerable} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder remoteSteerable(Boolean value) {
                this.remoteSteerable = value;
                return this;
            }

            /**
             * Sets the {@code continuePendingWork} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder continuePendingWork(Boolean value) {
                this.continuePendingWork = value;
                return this;
            }

            /**
             * Sets the {@code responsesReasoningKept} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder responsesReasoningKept(Boolean value) {
                this.responsesReasoningKept = value;
                return this;
            }

            /**
             * Sets the {@code responsesReasoningOverridden} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder responsesReasoningOverridden(Boolean value) {
                this.responsesReasoningOverridden = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionResumeEventData build() {
                return new SessionResumeEventData(maxToolTurns, providerRouting, WireJson.required(resumeTime, "resumeTime"), WireJson.required(eventCount, "eventCount"), eventsFileSizeBytes,
                        selectedModel, providerId, reasoningEffort, reasoningEffortModel, reasoningEffortManaged, reasoningSummary, verbosity, serviceTier, contextTier, contextTierManaged, autoTier,
                        autoTierManaged, sessionLimits, context, alreadyInUse, sessionWasActive, remoteSteerable, continuePendingWork, responsesReasoningKept, responsesReasoningOverridden,
                        WireJson.explicitNulls($explicitNulls::contains, "providerRouting", "contextTier", "sessionLimits"));
            }
        }

        @com.fasterxml.jackson.annotation.JsonAnyGetter
        @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
        public java.util.Map<String, Object> $nullableProperties() {
            return WireJson.nullProperties($explicitNulls, providerRouting == null ? "providerRouting" : null, contextTier == null ? "contextTier" : null, sessionLimits == null ? "sessionLimits" : null);
        }

        public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionResumeEventData> {
            @Override
            public SessionResumeEventData deserialize(com.fasterxml.jackson.core.JsonParser parser,
                    com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
                var tree = WireJson.readObject(parser, context, SessionResumeEventData.class);
                var $explicitNulls = WireJson.explicitNulls(tree, "providerRouting", "contextTier", "sessionLimits");
                return new SessionResumeEventData(WireJson.readProperty(context, tree, "maxToolTurns", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "providerRouting", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "resumeTime", new com.fasterxml.jackson.core.type.TypeReference<OffsetDateTime>() {}), WireJson.readProperty(context, tree, "eventCount", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "eventsFileSizeBytes", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "selectedModel", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "providerId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "reasoningEffort", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "reasoningEffortModel", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "reasoningEffortManaged", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "reasoningSummary", new com.fasterxml.jackson.core.type.TypeReference<ReasoningSummary>() {}), WireJson.readProperty(context, tree, "verbosity", new com.fasterxml.jackson.core.type.TypeReference<Verbosity>() {}), WireJson.readProperty(context, tree, "serviceTier", new com.fasterxml.jackson.core.type.TypeReference<ServiceTierOptions>() {}), WireJson.readProperty(context, tree, "contextTier", new com.fasterxml.jackson.core.type.TypeReference<ContextTier>() {}), WireJson.readProperty(context, tree, "contextTierManaged", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "autoTier", new com.fasterxml.jackson.core.type.TypeReference<AutoTier>() {}), WireJson.readProperty(context, tree, "autoTierManaged", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "sessionLimits", new com.fasterxml.jackson.core.type.TypeReference<SessionLimitsConfig>() {}), WireJson.readProperty(context, tree, "context", new com.fasterxml.jackson.core.type.TypeReference<WorkingDirectoryContext>() {}), WireJson.readProperty(context, tree, "alreadyInUse", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "sessionWasActive", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "remoteSteerable", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "continuePendingWork", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "responsesReasoningKept", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "responsesReasoningOverridden", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
            }
        }
    }
}

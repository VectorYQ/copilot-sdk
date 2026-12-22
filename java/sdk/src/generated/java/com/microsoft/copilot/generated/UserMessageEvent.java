/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.List;

/**
 * Session event "user.message". Payload of `user.message` with displayed and model-transformed content, attachments, source/delivery metadata, actor attribution, mode, and telemetry IDs.
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class UserMessageEvent extends SessionEvent {

    @Override
    public String getType() { return "user.message"; }

    @JsonProperty("data")
    private UserMessageEventData data;

    public UserMessageEventData getData() { return data; }
    public void setData(UserMessageEventData data) { this.data = data; }

    /** Data payload for {@link UserMessageEvent}. */
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    @com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserMessageEventData.$NullableDeserializer.class)
    public record UserMessageEventData(
        /** Ordered host instructions delivered immediately before this message. */
        @JsonProperty("hostInstructionsBefore") List<HostInstructionData> hostInstructionsBefore,
        /** Ordered host instructions delivered immediately after this message. */
        @JsonProperty("hostInstructionsAfter") List<HostInstructionData> hostInstructionsAfter,
        /** IDs of accepted assistant messages that caused this delivered inter-agent prompt, referring to assistant.message.data.messageId across the agent tree. Captured when sending and retained through queued or immediate delivery. An empty list means no model-produced dependency; absence means provenance is unavailable. */
        @JsonProperty("causalDependencies") List<String> causalDependencies,
        /** The user's message text as displayed in the timeline */
        @JsonProperty("content") String content,
        /** Provider reasoning settings anchored before this model-facing message for cache-stable replay; the historical responsesReasoning name is retained for compatibility */
        @JsonProperty("responsesReasoning") ResponsesReasoning responsesReasoning,
        /** Provider output format anchored before this model-facing message for cache-stable replay */
        @JsonProperty("responsesTextFormat") ResponsesTextFormat responsesTextFormat,
        /** Stable identity of the logical user message, matching the ID returned by send and retained by pending queue snapshots */
        @JsonProperty("messageId") String messageId,
        /** Opaque clientTurnId the caller supplied on the send that delivered this message, echoed when the message is consumed, whether it started a turn, drained from the queue or was consumed as steering. Absent when that send supplied none. */
        @JsonProperty("clientTurnId") String clientTurnId,
        /** Transformed version of the message sent to the model, with XML wrapping, timestamps, and other augmentations for prompt caching */
        @JsonProperty("transformedContent") String transformedContent,
        /** Whether the submitted prompt or attachments contain a task, before adding generated context such as timestamps; independent of timeline display text. Absent in older events. */
        @JsonProperty("hasSubmittedTask") Boolean hasSubmittedTask,
        /** Files, selections, or GitHub references attached to the message */
        @JsonProperty("attachments") List<Object> attachments,
        /** Normalized document MIME types that were sent natively instead of through tagged_files XML */
        @JsonProperty("supportedNativeDocumentMimeTypes") List<String> supportedNativeDocumentMimeTypes,
        /** Path-backed native document attachments that stayed on the tagged_files path flow because native upload could not read them or would exceed the request size limit */
        @JsonProperty("nativeDocumentPathFallbackPaths") List<String> nativeDocumentPathFallbackPaths,
        /** Origin of this message, used for timeline filtering and attribution (e.g., `skill-pdf` for hidden skill injection or `agent-&lt;agent-id>` for an inter-agent prompt) */
        @JsonProperty("source") String source,
        /** True when the host marked this message as written by an agent and delivered in the user role, such as the kickoff of a session another agent created. Only automatic permission decisions read it; absent in other messages and in older events. */
        @JsonProperty("agentAuthored") Boolean agentAuthored,
        /** How this message was delivered to the agentic loop relative to loop state (idle-start vs. steering/queued while busy). The timing axis; combine with `source` (origin) for the full picture. Used for telemetry attribution. */
        @JsonProperty("delivery") UserMessageDelivery delivery,
        /** The agent mode that was active when this message was sent */
        @JsonProperty("agentMode") UserMessageAgentMode agentMode,
        /** True when this user message was auto-injected by autopilot's continuation loop rather than typed by the user; used to distinguish autopilot-driven turns in telemetry. */
        @JsonProperty("isAutopilotContinuation") Boolean isAutopilotContinuation,
        /** CAPI interaction ID for correlating this user message with its turn */
        @JsonProperty("interactionId") String interactionId,
        /** The agent-loop turn ID that consumed this message; absent when no agent-loop turn consumed it */
        @JsonProperty("turnId") String turnId,
        /** Parent agent task ID for background telemetry correlated to this user turn */
        @JsonProperty("parentAgentTaskId") String parentAgentTaskId,
        /** GitHub login attributed by the host to the multiplayer participant who sent this message. Absent when the host did not provide participant attribution. */
        @JsonProperty("actorLogin") String actorLogin,
        @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public UserMessageEventData { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
            private List<HostInstructionData> hostInstructionsBefore;
            private List<HostInstructionData> hostInstructionsAfter;
            private List<String> causalDependencies;
            private String content;
            private ResponsesReasoning responsesReasoning;
            private ResponsesTextFormat responsesTextFormat;
            private String messageId;
            private String clientTurnId;
            private String transformedContent;
            private Boolean hasSubmittedTask;
            private List<Object> attachments;
            private List<String> supportedNativeDocumentMimeTypes;
            private List<String> nativeDocumentPathFallbackPaths;
            private String source;
            private Boolean agentAuthored;
            private UserMessageDelivery delivery;
            private UserMessageAgentMode agentMode;
            private Boolean isAutopilotContinuation;
            private String interactionId;
            private String turnId;
            private String parentAgentTaskId;
            private String actorLogin;
            private boolean $presence21;

            /**
             * Sets the {@code hostInstructionsBefore} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder hostInstructionsBefore(List<HostInstructionData> value) {
                this.hostInstructionsBefore = value;
                return this;
            }

            /**
             * Sets the {@code hostInstructionsAfter} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder hostInstructionsAfter(List<HostInstructionData> value) {
                this.hostInstructionsAfter = value;
                return this;
            }

            /**
             * Sets the {@code causalDependencies} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder causalDependencies(List<String> value) {
                this.causalDependencies = value;
                return this;
            }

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
             * Sets the {@code responsesReasoning} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder responsesReasoning(ResponsesReasoning value) {
                this.responsesReasoning = value;
                return this;
            }

            /**
             * Sets the {@code responsesTextFormat} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder responsesTextFormat(ResponsesTextFormat value) {
                this.responsesTextFormat = value;
                return this;
            }

            /**
             * Sets the {@code messageId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder messageId(String value) {
                this.messageId = value;
                return this;
            }

            /**
             * Sets the {@code clientTurnId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder clientTurnId(String value) {
                this.clientTurnId = value;
                return this;
            }

            /**
             * Sets the {@code transformedContent} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder transformedContent(String value) {
                this.transformedContent = value;
                return this;
            }

            /**
             * Sets the {@code hasSubmittedTask} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder hasSubmittedTask(Boolean value) {
                this.hasSubmittedTask = value;
                return this;
            }

            /**
             * Sets the {@code attachments} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder attachments(List<Object> value) {
                this.attachments = value;
                return this;
            }

            /**
             * Sets the {@code supportedNativeDocumentMimeTypes} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder supportedNativeDocumentMimeTypes(List<String> value) {
                this.supportedNativeDocumentMimeTypes = value;
                return this;
            }

            /**
             * Sets the {@code nativeDocumentPathFallbackPaths} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder nativeDocumentPathFallbackPaths(List<String> value) {
                this.nativeDocumentPathFallbackPaths = value;
                return this;
            }

            /**
             * Sets the {@code source} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder source(String value) {
                this.source = value;
                return this;
            }

            /**
             * Sets the {@code agentAuthored} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder agentAuthored(Boolean value) {
                this.agentAuthored = value;
                return this;
            }

            /**
             * Sets the {@code delivery} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder delivery(UserMessageDelivery value) {
                this.delivery = value;
                return this;
            }

            /**
             * Sets the {@code agentMode} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder agentMode(UserMessageAgentMode value) {
                this.agentMode = value;
                return this;
            }

            /**
             * Sets the {@code isAutopilotContinuation} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder isAutopilotContinuation(Boolean value) {
                this.isAutopilotContinuation = value;
                return this;
            }

            /**
             * Sets the {@code interactionId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder interactionId(String value) {
                this.interactionId = value;
                return this;
            }

            /**
             * Sets the {@code turnId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder turnId(String value) {
                this.turnId = value;
                return this;
            }

            /**
             * Sets the {@code parentAgentTaskId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder parentAgentTaskId(String value) {
                this.parentAgentTaskId = value;
                return this;
            }

            /**
             * Sets the {@code actorLogin} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder actorLogin(String value) {
                this.actorLogin = value;
                this.$presence21 = true;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public UserMessageEventData build() {
                if (content == null) throw new IllegalStateException("Missing required property: content");
                java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
                if ($presence21 && actorLogin == null) $explicitNulls.add("actorLogin");
                return new UserMessageEventData(hostInstructionsBefore, hostInstructionsAfter, causalDependencies, content, responsesReasoning, responsesTextFormat, messageId, clientTurnId, transformedContent, hasSubmittedTask, attachments, supportedNativeDocumentMimeTypes, nativeDocumentPathFallbackPaths, source, agentAuthored, delivery, agentMode, isAutopilotContinuation, interactionId, turnId, parentAgentTaskId, actorLogin, $explicitNulls);
            }
        }

        @com.fasterxml.jackson.annotation.JsonAnyGetter
        @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
        public java.util.Map<String, Object> $nullableProperties() {
            java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
            if ($explicitNulls.contains("actorLogin") && actorLogin == null) values.put("actorLogin", null);
            return values;
        }

        public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserMessageEventData> {
            @Override
            public UserMessageEventData deserialize(com.fasterxml.jackson.core.JsonParser parser,
                    com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
                com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
                if (!tree.isObject()) return context.reportInputMismatch(UserMessageEventData.class, "Expected a JSON object");
                java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
                if (tree.has("actorLogin") && tree.get("actorLogin").isNull()) $explicitNulls.add("actorLogin");
                return new UserMessageEventData(readProperty(context, tree, "hostInstructionsBefore", new com.fasterxml.jackson.core.type.TypeReference<List<HostInstructionData>>() {}), readProperty(context, tree, "hostInstructionsAfter", new com.fasterxml.jackson.core.type.TypeReference<List<HostInstructionData>>() {}), readProperty(context, tree, "causalDependencies", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "content", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "responsesReasoning", new com.fasterxml.jackson.core.type.TypeReference<ResponsesReasoning>() {}), readProperty(context, tree, "responsesTextFormat", new com.fasterxml.jackson.core.type.TypeReference<ResponsesTextFormat>() {}), readProperty(context, tree, "messageId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "clientTurnId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "transformedContent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "hasSubmittedTask", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "attachments", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), readProperty(context, tree, "supportedNativeDocumentMimeTypes", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "nativeDocumentPathFallbackPaths", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "agentAuthored", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "delivery", new com.fasterxml.jackson.core.type.TypeReference<UserMessageDelivery>() {}), readProperty(context, tree, "agentMode", new com.fasterxml.jackson.core.type.TypeReference<UserMessageAgentMode>() {}), readProperty(context, tree, "isAutopilotContinuation", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "interactionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "turnId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "parentAgentTaskId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "actorLogin", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
            }

            private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                    com.fasterxml.jackson.databind.JsonNode tree, String name,
                    com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
                if (!tree.has(name)) return null;
                return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
            }
        }
    }
}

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
 * Session event "external_tool.requested". External tool invocation request for client-side tool execution
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ExternalToolRequestedEvent extends SessionEvent {

    @Override
    public String getType() { return "external_tool.requested"; }

    @JsonProperty("data")
    private ExternalToolRequestedEventData data;

    public ExternalToolRequestedEventData getData() { return data; }
    public void setData(ExternalToolRequestedEventData data) { this.data = data; }

    /** Data payload for {@link ExternalToolRequestedEvent}. */
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    @com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ExternalToolRequestedEventData.$NullableDeserializer.class)
    public record ExternalToolRequestedEventData(
        /** Whether the tool definition had an SDK handler when this request was dispatched. */
        @JsonProperty("hasHandler") Boolean hasHandler,
        /** Unique identifier for this request; used to respond via session.respondToExternalTool() */
        @JsonProperty("requestId") String requestId,
        /** Session ID that this external tool request belongs to */
        @JsonProperty("sessionId") String sessionId,
        /** Tool call ID assigned to this external tool invocation */
        @JsonProperty("toolCallId") String toolCallId,
        /** Name of the external tool to invoke */
        @JsonProperty("toolName") String toolName,
        /** Stable provider identity captured with an extension-owned tool definition; hosts use it to route the request to the same provider that was offered to the model */
        @JsonProperty("providerId") String providerId,
        /** Arguments to pass to the external tool */
        @JsonProperty("arguments") Object arguments,
        /** Active session working directory, when known. */
        @JsonProperty("workingDirectory") String workingDirectory,
        /** W3C Trace Context traceparent header for the execute_tool span */
        @JsonProperty("traceparent") String traceparent,
        /** W3C Trace Context tracestate header for the execute_tool span */
        @JsonProperty("tracestate") String tracestate,
        @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public ExternalToolRequestedEventData { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
            private Boolean hasHandler;
            private String requestId;
            private String sessionId;
            private String toolCallId;
            private String toolName;
            private String providerId;
            private Object arguments;
            private String workingDirectory;
            private String traceparent;
            private String tracestate;

            /**
             * Sets the {@code hasHandler} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder hasHandler(Boolean value) {
                this.hasHandler = value;
                return this;
            }

            /**
             * Sets the {@code requestId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder requestId(String value) {
                this.requestId = value;
                return this;
            }

            /**
             * Sets the {@code sessionId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder sessionId(String value) {
                this.sessionId = value;
                return this;
            }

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
             * Sets the {@code toolName} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder toolName(String value) {
                this.toolName = value;
                return this;
            }

            /**
             * Sets the {@code providerId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder providerId(String value) {
                this.providerId = WireJson.trackNull(this.$explicitNulls, "providerId", value);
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
             * Sets the {@code workingDirectory} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder workingDirectory(String value) {
                this.workingDirectory = value;
                return this;
            }

            /**
             * Sets the {@code traceparent} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder traceparent(String value) {
                this.traceparent = value;
                return this;
            }

            /**
             * Sets the {@code tracestate} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder tracestate(String value) {
                this.tracestate = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public ExternalToolRequestedEventData build() {
                return new ExternalToolRequestedEventData(hasHandler, WireJson.required(requestId, "requestId"), WireJson.required(sessionId, "sessionId"),
                        WireJson.required(toolCallId, "toolCallId"), WireJson.required(toolName, "toolName"), providerId, arguments, workingDirectory, traceparent, tracestate,
                        WireJson.explicitNulls($explicitNulls::contains, "providerId", "arguments"));
            }
        }

        @com.fasterxml.jackson.annotation.JsonAnyGetter
        @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
        public java.util.Map<String, Object> $nullableProperties() {
            return WireJson.nullProperties($explicitNulls, providerId == null ? "providerId" : null, arguments == null ? "arguments" : null);
        }

        public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ExternalToolRequestedEventData> {
            @Override
            public ExternalToolRequestedEventData deserialize(com.fasterxml.jackson.core.JsonParser parser,
                    com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
                var tree = WireJson.readObject(parser, context, ExternalToolRequestedEventData.class);
                var $explicitNulls = WireJson.explicitNulls(tree, "providerId", "arguments");
                return new ExternalToolRequestedEventData(WireJson.readProperty(context, tree, "hasHandler", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "requestId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "toolCallId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "toolName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "providerId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "arguments", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "traceparent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "tracestate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
            }
        }
    }
}

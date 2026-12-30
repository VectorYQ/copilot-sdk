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

/**
 * Session event "session.canvas.recorded". Durable record that a canvas instance is open, used to restore open canvases on cold session resume. Intentionally omits the transient url and availability.
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionCanvasRecordedEvent extends SessionEvent {

    @Override
    public String getType() { return "session.canvas.recorded"; }

    @JsonProperty("data")
    private SessionCanvasRecordedEventData data;

    public SessionCanvasRecordedEventData getData() { return data; }
    public void setData(SessionCanvasRecordedEventData data) { this.data = data; }

    /** Data payload for {@link SessionCanvasRecordedEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    @com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionCanvasRecordedEventData.$NullableDeserializer.class)
    public record SessionCanvasRecordedEventData(
        /** Stable caller-supplied canvas instance identifier */
        @JsonProperty("instanceId") String instanceId,
        /** Owning provider identifier */
        @JsonProperty("extensionId") String extensionId,
        /** Provider-local canvas identifier */
        @JsonProperty("canvasId") String canvasId,
        /** Rendered title */
        @JsonProperty("title") String title,
        /** Input supplied when the instance was opened */
        @JsonProperty("input") Object input,
        @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionCanvasRecordedEventData { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
            private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            private String instanceId;
            private String extensionId;
            private String canvasId;
            private String title;
            private Object input;

            /**
             * Sets the {@code instanceId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder instanceId(String value) {
                this.instanceId = value;
                return this;
            }

            /**
             * Sets the {@code extensionId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder extensionId(String value) {
                this.extensionId = value;
                return this;
            }

            /**
             * Sets the {@code canvasId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder canvasId(String value) {
                this.canvasId = value;
                return this;
            }

            /**
             * Sets the {@code title} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder title(String value) {
                this.title = value;
                return this;
            }

            /**
             * Sets the {@code input} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder input(Object value) {
                this.input = WireJson.trackNull(this.$explicitNulls, "input", value);
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionCanvasRecordedEventData build() {
                return new SessionCanvasRecordedEventData(WireJson.required(instanceId, "instanceId"), WireJson.required(extensionId, "extensionId"), WireJson.required(canvasId, "canvasId"), title,
                        input, $explicitNulls);
            }
        }

        @com.fasterxml.jackson.annotation.JsonAnyGetter
        @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
        public java.util.Map<String, Object> $nullableProperties() {
            return WireJson.nullProperties($explicitNulls, input == null ? "input" : null);
        }

        public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionCanvasRecordedEventData> {
            @Override
            public SessionCanvasRecordedEventData deserialize(com.fasterxml.jackson.core.JsonParser parser,
                    com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
                var tree = WireJson.readObject(parser, context, SessionCanvasRecordedEventData.class);
                var $explicitNulls = WireJson.explicitNulls(tree, "input");
                return new SessionCanvasRecordedEventData(WireJson.readProperty(context, tree, "instanceId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "extensionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "canvasId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "title", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "input", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
            }
        }
    }
}

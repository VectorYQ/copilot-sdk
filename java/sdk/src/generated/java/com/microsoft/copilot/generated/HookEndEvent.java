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
 * Session event "hook.end". Hook invocation completion details including output, success status, and error information
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class HookEndEvent extends SessionEvent {

    @Override
    public String getType() { return "hook.end"; }

    @JsonProperty("data")
    private HookEndEventData data;

    public HookEndEventData getData() { return data; }
    public void setData(HookEndEventData data) { this.data = data; }

    /** Data payload for {@link HookEndEvent}. */
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    @com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = HookEndEventData.$NullableDeserializer.class)
    public record HookEndEventData(
        /** Identifier matching the corresponding hook.start event */
        @JsonProperty("hookInvocationId") String hookInvocationId,
        /** Type of hook that was invoked (e.g., "preToolUse", "postToolUse", "sessionStart") */
        @JsonProperty("hookType") String hookType,
        /** Output data produced by the hook. Durable and resumed postToolUse receipts may omit messages owned by a successful skill invocation and replace an unchanged skill sessionLog copy with an elision marker; hook-modified or re-sourced values are preserved, and the authoritative body remains in the skill invocation event. */
        @JsonProperty("output") Object output,
        /** Whether the hook completed successfully */
        @JsonProperty("success") Boolean success,
        /** Error details when the hook failed */
        @JsonProperty("error") HookEndError error,
        /** Tool call ID of the parent tool invocation when this event originates from a sub-agent */
        @JsonProperty("parentToolCallId") String parentToolCallId,
        @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public HookEndEventData { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
            private String hookInvocationId;
            private String hookType;
            private Object output;
            private Boolean success;
            private HookEndError error;
            private String parentToolCallId;

            /**
             * Sets the {@code hookInvocationId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder hookInvocationId(String value) {
                this.hookInvocationId = value;
                return this;
            }

            /**
             * Sets the {@code hookType} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder hookType(String value) {
                this.hookType = value;
                return this;
            }

            /**
             * Sets the {@code output} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder output(Object value) {
                this.output = WireJson.trackNull(this.$explicitNulls, "output", value);
                return this;
            }

            /**
             * Sets the {@code success} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder success(Boolean value) {
                this.success = value;
                return this;
            }

            /**
             * Sets the {@code error} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder error(HookEndError value) {
                this.error = value;
                return this;
            }

            /**
             * Sets the {@code parentToolCallId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder parentToolCallId(String value) {
                this.parentToolCallId = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public HookEndEventData build() {
                return new HookEndEventData(WireJson.required(hookInvocationId, "hookInvocationId"), WireJson.required(hookType, "hookType"), output, WireJson.required(success, "success"), error,
                        parentToolCallId, $explicitNulls);
            }
        }

        @com.fasterxml.jackson.annotation.JsonAnyGetter
        @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
        public java.util.Map<String, Object> $nullableProperties() {
            return WireJson.nullProperties($explicitNulls, output == null ? "output" : null);
        }

        public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<HookEndEventData> {
            @Override
            public HookEndEventData deserialize(com.fasterxml.jackson.core.JsonParser parser,
                    com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
                var tree = WireJson.readObject(parser, context, HookEndEventData.class);
                var $explicitNulls = WireJson.explicitNulls(tree, "output");
                return new HookEndEventData(WireJson.readProperty(context, tree, "hookInvocationId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "hookType", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "output", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "success", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<HookEndError>() {}), WireJson.readProperty(context, tree, "parentToolCallId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
            }
        }
    }
}

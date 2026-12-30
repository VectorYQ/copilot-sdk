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

/**
 * Slash-prefixed command string to enqueue for FIFO processing.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionCommandsEnqueueParams.$NullableDeserializer.class)
public record SessionCommandsEnqueueParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Slash-prefixed command string to enqueue, e.g. '/compact' or '/model gpt-4'. Queued FIFO with any in-flight items; if the session is idle, processing kicks off immediately. */
    @JsonProperty("command") String command,
    /** Optional user-facing text for the queue row. The command string is shown when omitted. */
    @JsonProperty("displayText") String displayText,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionCommandsEnqueueParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private String command;
        private String displayText;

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
         * Sets the {@code command} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder command(String value) {
            this.command = value;
            return this;
        }

        /**
         * Sets the {@code displayText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayText(String value) {
            this.displayText = WireJson.trackNull(this.$explicitNulls, "displayText", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionCommandsEnqueueParams build() {
            return new SessionCommandsEnqueueParams(sessionId, WireJson.required(command, "command"), displayText, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, displayText == null ? "displayText" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionCommandsEnqueueParams> {
        @Override
        public SessionCommandsEnqueueParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionCommandsEnqueueParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "displayText");
            return new SessionCommandsEnqueueParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "command", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "displayText", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

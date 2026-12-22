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
import java.util.List;

/**
 * Ordered session-log requests without fetching logs or opening a session.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = CloudTasksPlanSessionLogsResult.$NullableDeserializer.class)
record CloudTasksPlanSessionLogsResult(
    /** Whether at least one underlying session was selected. */
    @JsonProperty("found") Boolean found,
    /** Explicit caller order, or task sessions ordered by creation time. */
    @JsonProperty("sessionIds") List<String> sessionIds,
    /** Task name, then the first task-session name, or null when neither exists. */
    @JsonProperty("sessionName") String sessionName,
    /** Session identifiers and prompts in the selected order. */
    @JsonProperty("sessionLogs") List<CloudTasksSessionLog> sessionLogs,
    /** Diagnostic for the selected sessions, or null when no diagnostic exists. */
    @JsonProperty("debugMessage") String debugMessage,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CloudTasksPlanSessionLogsResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean found;
        private List<String> sessionIds;
        private String sessionName;
        private boolean $presence2;
        private List<CloudTasksSessionLog> sessionLogs;
        private String debugMessage;
        private boolean $presence4;

        /**
         * Sets the {@code found} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder found(Boolean value) {
            this.found = value;
            return this;
        }

        /**
         * Sets the {@code sessionIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionIds(List<String> value) {
            this.sessionIds = value;
            return this;
        }

        /**
         * Sets the {@code sessionName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionName(String value) {
            this.sessionName = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code sessionLogs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionLogs(List<CloudTasksSessionLog> value) {
            this.sessionLogs = value;
            return this;
        }

        /**
         * Sets the {@code debugMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder debugMessage(String value) {
            this.debugMessage = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CloudTasksPlanSessionLogsResult build() {
            if (found == null) throw new IllegalStateException("Missing required property: found");
            if (sessionIds == null) throw new IllegalStateException("Missing required property: sessionIds");
            if (sessionLogs == null) throw new IllegalStateException("Missing required property: sessionLogs");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && sessionName == null) $explicitNulls.add("sessionName");
            if ($presence4 && debugMessage == null) $explicitNulls.add("debugMessage");
            return new CloudTasksPlanSessionLogsResult(found, sessionIds, sessionName, sessionLogs, debugMessage, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sessionName") && sessionName == null) values.put("sessionName", null);
        if ($explicitNulls.contains("debugMessage") && debugMessage == null) values.put("debugMessage", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<CloudTasksPlanSessionLogsResult> {
        @Override
        public CloudTasksPlanSessionLogsResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(CloudTasksPlanSessionLogsResult.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("sessionName") && tree.get("sessionName").isNull()) $explicitNulls.add("sessionName");
            if (tree.has("debugMessage") && tree.get("debugMessage").isNull()) $explicitNulls.add("debugMessage");
            return new CloudTasksPlanSessionLogsResult(readProperty(context, tree, "found", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "sessionIds", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), readProperty(context, tree, "sessionName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "sessionLogs", new com.fasterxml.jackson.core.type.TypeReference<List<CloudTasksSessionLog>>() {}), readProperty(context, tree, "debugMessage", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

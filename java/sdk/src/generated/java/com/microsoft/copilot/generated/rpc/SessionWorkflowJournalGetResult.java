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
 * Result of reading a workflow journal entry.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionWorkflowJournalGetResult.$NullableDeserializer.class)
public record SessionWorkflowJournalGetResult(
    /** Whether the journal contained the requested key. */
    @JsonProperty("hit") Boolean hit,
    /** Cached JSON result. The hit field distinguishes a cached JSON null from a miss. */
    @JsonProperty("resultJson") Object resultJson,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionWorkflowJournalGetResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean hit;
        private Object resultJson;

        /**
         * Sets the {@code hit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hit(Boolean value) {
            this.hit = value;
            return this;
        }

        /**
         * Sets the {@code resultJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resultJson(Object value) {
            this.resultJson = WireJson.trackNull(this.$explicitNulls, "resultJson", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionWorkflowJournalGetResult build() {
            return new SessionWorkflowJournalGetResult(WireJson.required(hit, "hit"), resultJson, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, resultJson == null ? "resultJson" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionWorkflowJournalGetResult> {
        @Override
        public SessionWorkflowJournalGetResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionWorkflowJournalGetResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "resultJson");
            return new SessionWorkflowJournalGetResult(WireJson.readProperty(context, tree, "hit", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "resultJson", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

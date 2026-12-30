/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * A transient presentation update. Logs and telemetry remain runtime-owned.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelsEvent.$NullableDeserializer.class)
public record LocalModelsEvent(
    /** Monotonic manager revision associated with this update. */
    @JsonProperty("revision") Long revision,
    /** Host notification or model-list refresh. */
    @JsonProperty("type") LocalModelsEventType type,
    /** Whether current internal-registry access is necessary to display this notification. */
    @JsonProperty("requiresDevAccess") Boolean requiresDevAccess,
    /** Message absent for a model-list refresh. */
    @JsonProperty("message") LocalModelTimelineMessage message,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /** Host notification or model-list refresh. */
    public enum LocalModelsEventType {
        /** The {@code notify} variant. */
        NOTIFY("notify"),
        /** The {@code refresh} variant. */
        REFRESH("refresh");

        private final String value;
        LocalModelsEventType(String value) { this.value = value; }
        @com.fasterxml.jackson.annotation.JsonValue
        public String getValue() { return value; }
        @com.fasterxml.jackson.annotation.JsonCreator
        public static LocalModelsEventType fromValue(String value) {
            return WireJson.enumValue(values(), LocalModelsEventType::getValue, value, "LocalModelsEventType");
        }
    }

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelsEvent { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Long revision;
        private LocalModelsEventType type;
        private Boolean requiresDevAccess;
        private LocalModelTimelineMessage message;

        /**
         * Sets the {@code revision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder revision(Long value) {
            this.revision = value;
            return this;
        }

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder type(LocalModelsEventType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code requiresDevAccess} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder requiresDevAccess(Boolean value) {
            this.requiresDevAccess = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(LocalModelTimelineMessage value) {
            this.message = WireJson.trackNull(this.$explicitNulls, "message", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelsEvent build() {
            return new LocalModelsEvent(WireJson.required(revision, "revision"), WireJson.required(type, "type"), WireJson.required(requiresDevAccess, "requiresDevAccess"), message, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, message == null ? "message" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelsEvent> {
        @Override
        public LocalModelsEvent deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelsEvent.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "message");
            return new LocalModelsEvent(WireJson.readProperty(context, tree, "revision", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<LocalModelsEventType>() {}), WireJson.readProperty(context, tree, "requiresDevAccess", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "message", new com.fasterxml.jackson.core.type.TypeReference<LocalModelTimelineMessage>() {}), $explicitNulls);
        }
    }
}

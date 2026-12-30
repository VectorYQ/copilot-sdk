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
 * A single citation occurrence linking a span of generated text to a supporting source.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = CitationReference.$NullableDeserializer.class)
public record CitationReference(
    /** Identifier of the CitationSource this reference points to (CitationSource.id). */
    @JsonProperty("sourceId") String sourceId,
    /** The exact text from the source that supports the cited span, when provided by the model. */
    @JsonProperty("citedText") String citedText,
    /** Location within the source that supports the cited span, when the provider reports one. */
    @JsonProperty("location") Object location,
    /** Provider-native citation correlation data (e.g. Anthropic search_result_index / document_index), passed through opaquely for debugging and forward compatibility. */
    @JsonProperty("providerMetadata") Object providerMetadata,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public CitationReference { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sourceId;
        private String citedText;
        private Object location;
        private Object providerMetadata;

        /**
         * Sets the {@code sourceId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sourceId(String value) {
            this.sourceId = value;
            return this;
        }

        /**
         * Sets the {@code citedText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder citedText(String value) {
            this.citedText = value;
            return this;
        }

        /**
         * Sets the {@code location} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder location(Object value) {
            this.location = value;
            return this;
        }

        /**
         * Sets the {@code providerMetadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder providerMetadata(Object value) {
            this.providerMetadata = WireJson.trackNull(this.$explicitNulls, "providerMetadata", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CitationReference build() {
            return new CitationReference(WireJson.required(sourceId, "sourceId"), citedText, location, providerMetadata, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, providerMetadata == null ? "providerMetadata" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<CitationReference> {
        @Override
        public CitationReference deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, CitationReference.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "providerMetadata");
            return new CitationReference(WireJson.readProperty(context, tree, "sourceId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "citedText", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "location", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "providerMetadata", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

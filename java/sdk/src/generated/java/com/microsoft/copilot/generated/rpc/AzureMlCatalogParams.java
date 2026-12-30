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
 * Lists models eligible for local use before a chat session exists.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AzureMlCatalogParams.$NullableDeserializer.class)
public record AzureMlCatalogParams(
    /** Ask for the staff registry; the server also verifies its own authenticated identity. */
    @JsonProperty("includeDev") Boolean includeDev,
    /** An explicit user refresh retries a cached sign-in failure. */
    @JsonProperty("retryMode") AzureMlCatalogRetryMode retryMode,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public AzureMlCatalogParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean includeDev;
        private AzureMlCatalogRetryMode retryMode;

        /**
         * Sets the {@code includeDev} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder includeDev(Boolean value) {
            this.includeDev = value;
            return this;
        }

        /**
         * Sets the {@code retryMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retryMode(AzureMlCatalogRetryMode value) {
            this.retryMode = WireJson.trackNull(this.$explicitNulls, "retryMode", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AzureMlCatalogParams build() {
            return new AzureMlCatalogParams(WireJson.required(includeDev, "includeDev"), retryMode, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, retryMode == null ? "retryMode" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AzureMlCatalogParams> {
        @Override
        public AzureMlCatalogParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AzureMlCatalogParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "retryMode");
            return new AzureMlCatalogParams(WireJson.readProperty(context, tree, "includeDev", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "retryMode", new com.fasterxml.jackson.core.type.TypeReference<AzureMlCatalogRetryMode>() {}), $explicitNulls);
        }
    }
}

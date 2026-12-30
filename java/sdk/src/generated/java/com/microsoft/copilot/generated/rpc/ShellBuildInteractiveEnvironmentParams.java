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
import java.util.Map;

/**
 * Caller-owned environment to filter under the runtime's interactive-shell credential policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ShellBuildInteractiveEnvironmentParams.$NullableDeserializer.class)
public record ShellBuildInteractiveEnvironmentParams(
    /** Environment supplied by the host that will launch the shell. */
    @JsonProperty("hostEnvironment") Map<String, String> hostEnvironment,
    /** Additional variable names to omit, in addition to the runtime's required filters. */
    @JsonProperty("additionalBlockedNames") List<String> additionalBlockedNames,
    /** Whether the shell host treats environment names as case-insensitive. Defaults to the runtime platform when omitted. */
    @JsonProperty("caseInsensitive") Boolean caseInsensitive,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ShellBuildInteractiveEnvironmentParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Map<String, String> hostEnvironment;
        private List<String> additionalBlockedNames;
        private Boolean caseInsensitive;

        /**
         * Sets the {@code hostEnvironment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostEnvironment(Map<String, String> value) {
            this.hostEnvironment = value;
            return this;
        }

        /**
         * Sets the {@code additionalBlockedNames} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalBlockedNames(List<String> value) {
            this.additionalBlockedNames = value;
            return this;
        }

        /**
         * Sets the {@code caseInsensitive} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder caseInsensitive(Boolean value) {
            this.caseInsensitive = WireJson.trackNull(this.$explicitNulls, "caseInsensitive", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ShellBuildInteractiveEnvironmentParams build() {
            return new ShellBuildInteractiveEnvironmentParams(WireJson.required(hostEnvironment, "hostEnvironment"), WireJson.required(additionalBlockedNames, "additionalBlockedNames"),
                    caseInsensitive, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, caseInsensitive == null ? "caseInsensitive" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ShellBuildInteractiveEnvironmentParams> {
        @Override
        public ShellBuildInteractiveEnvironmentParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ShellBuildInteractiveEnvironmentParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "caseInsensitive");
            return new ShellBuildInteractiveEnvironmentParams(WireJson.readProperty(context, tree, "hostEnvironment", new com.fasterxml.jackson.core.type.TypeReference<Map<String, String>>() {}), WireJson.readProperty(context, tree, "additionalBlockedNames", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "caseInsensitive", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }

    @Override
    public String toString() {
        return "ShellBuildInteractiveEnvironmentParams[hostEnvironment=" + (hostEnvironment == null ? null : "<redacted>") + ", additionalBlockedNames=" + additionalBlockedNames + ", caseInsensitive=" + caseInsensitive + ", $explicitNulls=" + $explicitNulls + "]";
    }
}

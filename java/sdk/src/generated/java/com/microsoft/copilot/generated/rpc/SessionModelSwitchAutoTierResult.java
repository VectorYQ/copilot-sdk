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
 * Immediate acknowledgement and Auto preference snapshot after a switch request. This result never implies that a pending preference committed.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionModelSwitchAutoTierResult.$NullableDeserializer.class)
public record SessionModelSwitchAutoTierResult(
    /** Immediate request status. `pending` means accepted but not committed. */
    @JsonProperty("status") ModelSwitchAutoTierStatus status,
    /** Auto preference currently committed for the session. */
    @JsonProperty("effectiveAutoTier") AutoTier effectiveAutoTier,
    /** Copilot Fusion tier that effectiveAutoTier serves, resolved from the session's Auto tier metadata. An open string: known values include `standard`, `high`, and `max`; other provider-defined values may appear. Omitted when no Auto preference is committed, it is not a Fusion tier, or Auto metadata has not been discovered (for example after cold resume, before session.model.list). Fusion fields cover only effective and pending preferences; resolve activatingAutoTier and supersededAutoTier against auto.tiers[].fusionTier from session.model.list. */
    @JsonProperty("effectiveFusionTier") String effectiveFusionTier,
    /** Latest unclaimed Auto preference waiting for a future user turn. */
    @JsonProperty("pendingAutoTier") AutoTier pendingAutoTier,
    /** Copilot Fusion tier that pendingAutoTier serves, resolved from the session's Auto tier metadata. An open string: known values include `standard`, `high`, and `max`; other provider-defined values may appear. Omitted when no preference is pending, it is not a Fusion tier, or Auto metadata has not been discovered (for example after cold resume, before session.model.list). */
    @JsonProperty("pendingFusionTier") String pendingFusionTier,
    /** Auto preference currently claimed by an in-progress activation. Null means the activation is returning to provider-default routing. */
    @JsonProperty("activatingAutoTier") AutoTier activatingAutoTier,
    /** Earlier unclaimed preference replaced by this request. This can be present with either status, including when selecting the effective preference cancels pending work. */
    @JsonProperty("supersededAutoTier") AutoTier supersededAutoTier,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionModelSwitchAutoTierResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ModelSwitchAutoTierStatus status;
        private AutoTier effectiveAutoTier;
        private String effectiveFusionTier;
        private AutoTier pendingAutoTier;
        private String pendingFusionTier;
        private AutoTier activatingAutoTier;
        private AutoTier supersededAutoTier;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder status(ModelSwitchAutoTierStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code effectiveAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder effectiveAutoTier(AutoTier value) {
            this.effectiveAutoTier = value;
            return this;
        }

        /**
         * Sets the {@code effectiveFusionTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder effectiveFusionTier(String value) {
            this.effectiveFusionTier = value;
            return this;
        }

        /**
         * Sets the {@code pendingAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pendingAutoTier(AutoTier value) {
            this.pendingAutoTier = WireJson.trackNull(this.$explicitNulls, "pendingAutoTier", value);
            return this;
        }

        /**
         * Sets the {@code pendingFusionTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pendingFusionTier(String value) {
            this.pendingFusionTier = value;
            return this;
        }

        /**
         * Sets the {@code activatingAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder activatingAutoTier(AutoTier value) {
            this.activatingAutoTier = WireJson.trackNull(this.$explicitNulls, "activatingAutoTier", value);
            return this;
        }

        /**
         * Sets the {@code supersededAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder supersededAutoTier(AutoTier value) {
            this.supersededAutoTier = WireJson.trackNull(this.$explicitNulls, "supersededAutoTier", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelSwitchAutoTierResult build() {
            return new SessionModelSwitchAutoTierResult(WireJson.required(status, "status"), effectiveAutoTier, effectiveFusionTier, pendingAutoTier, pendingFusionTier, activatingAutoTier,
                    supersededAutoTier, WireJson.explicitNulls($explicitNulls::contains, "pendingAutoTier", "activatingAutoTier", "supersededAutoTier"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, pendingAutoTier == null ? "pendingAutoTier" : null, activatingAutoTier == null ? "activatingAutoTier" : null,
                supersededAutoTier == null ? "supersededAutoTier" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionModelSwitchAutoTierResult> {
        @Override
        public SessionModelSwitchAutoTierResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionModelSwitchAutoTierResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "pendingAutoTier", "activatingAutoTier", "supersededAutoTier");
            return new SessionModelSwitchAutoTierResult(WireJson.readProperty(context, tree, "status", new com.fasterxml.jackson.core.type.TypeReference<ModelSwitchAutoTierStatus>() {}), WireJson.readProperty(context, tree, "effectiveAutoTier", new com.fasterxml.jackson.core.type.TypeReference<AutoTier>() {}), WireJson.readProperty(context, tree, "effectiveFusionTier", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "pendingAutoTier", new com.fasterxml.jackson.core.type.TypeReference<AutoTier>() {}), WireJson.readProperty(context, tree, "pendingFusionTier", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "activatingAutoTier", new com.fasterxml.jackson.core.type.TypeReference<AutoTier>() {}), WireJson.readProperty(context, tree, "supersededAutoTier", new com.fasterxml.jackson.core.type.TypeReference<AutoTier>() {}), $explicitNulls);
        }
    }
}

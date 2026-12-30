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
 * Microsoft 365 Copilot enterprise quota and monthly AI credit usage. Omitted or null quantities are unknown.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = M365QuotaSnapshot.$NullableDeserializer.class)
public record M365QuotaSnapshot(
    /** Quota source reported by Microsoft 365. */
    @JsonProperty("source") String source,
    /** Metered service, for example CopilotCode. */
    @JsonProperty("service") String service,
    /** Access decision, for example allowed, denied or not_required. */
    @JsonProperty("accessState") String accessState,
    /** Capacity decision, for example available, exhausted or not_applicable. */
    @JsonProperty("capacityState") String capacityState,
    /** Whether the quota check passed, independently of the numeric balance. */
    @JsonProperty("hasQuota") Boolean hasQuota,
    /** Explanation of the service decision. */
    @JsonProperty("reason") String reason,
    /** Monthly AI credit entitlement. -1 means the entitlement is uncapped. */
    @JsonProperty("entitledQuantity") Long entitledQuantity,
    /** Remaining AI credits, including shared limits. -1 means no applicable cap limits the balance. */
    @JsonProperty("availableQuantity") Long availableQuantity,
    /** Availability of usage reporting, for example available, no_policy or unavailable. */
    @JsonProperty("usageState") String usageState,
    /** Unit of consumedQuantity, for example ai_credits. */
    @JsonProperty("usageUnit") String usageUnit,
    /** Scope of consumption, for example user. */
    @JsonProperty("usageScope") String usageScope,
    /** Month-to-date consumption, not the difference between entitlement and balance. */
    @JsonProperty("consumedQuantity") Double consumedQuantity,
    /** Time Microsoft 365 queried consumption, in ISO 8601 format. */
    @JsonProperty("usageQueriedAt") String usageQueriedAt,
    /** Start of the UTC monthly reporting period, in ISO 8601 format. */
    @JsonProperty("usageCycleStart") String usageCycleStart,
    /** End of the reporting period in ISO 8601 format, not a guaranteed balance reset. */
    @JsonProperty("usageResetOn") String usageResetOn,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public M365QuotaSnapshot { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String source;
        private String service;
        private String accessState;
        private String capacityState;
        private Boolean hasQuota;
        private String reason;
        private Long entitledQuantity;
        private Long availableQuantity;
        private String usageState;
        private String usageUnit;
        private String usageScope;
        private Double consumedQuantity;
        private String usageQueriedAt;
        private String usageCycleStart;
        private String usageResetOn;

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(String value) {
            this.source = WireJson.trackNull(this.$explicitNulls, "source", value);
            return this;
        }

        /**
         * Sets the {@code service} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder service(String value) {
            this.service = WireJson.trackNull(this.$explicitNulls, "service", value);
            return this;
        }

        /**
         * Sets the {@code accessState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder accessState(String value) {
            this.accessState = WireJson.trackNull(this.$explicitNulls, "accessState", value);
            return this;
        }

        /**
         * Sets the {@code capacityState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder capacityState(String value) {
            this.capacityState = WireJson.trackNull(this.$explicitNulls, "capacityState", value);
            return this;
        }

        /**
         * Sets the {@code hasQuota} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasQuota(Boolean value) {
            this.hasQuota = WireJson.trackNull(this.$explicitNulls, "hasQuota", value);
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reason(String value) {
            this.reason = WireJson.trackNull(this.$explicitNulls, "reason", value);
            return this;
        }

        /**
         * Sets the {@code entitledQuantity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder entitledQuantity(Long value) {
            this.entitledQuantity = WireJson.trackNull(this.$explicitNulls, "entitledQuantity", value);
            return this;
        }

        /**
         * Sets the {@code availableQuantity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder availableQuantity(Long value) {
            this.availableQuantity = WireJson.trackNull(this.$explicitNulls, "availableQuantity", value);
            return this;
        }

        /**
         * Sets the {@code usageState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageState(String value) {
            this.usageState = WireJson.trackNull(this.$explicitNulls, "usageState", value);
            return this;
        }

        /**
         * Sets the {@code usageUnit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageUnit(String value) {
            this.usageUnit = WireJson.trackNull(this.$explicitNulls, "usageUnit", value);
            return this;
        }

        /**
         * Sets the {@code usageScope} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageScope(String value) {
            this.usageScope = WireJson.trackNull(this.$explicitNulls, "usageScope", value);
            return this;
        }

        /**
         * Sets the {@code consumedQuantity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder consumedQuantity(Double value) {
            this.consumedQuantity = WireJson.trackNull(this.$explicitNulls, "consumedQuantity", value);
            return this;
        }

        /**
         * Sets the {@code usageQueriedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageQueriedAt(String value) {
            this.usageQueriedAt = WireJson.trackNull(this.$explicitNulls, "usageQueriedAt", value);
            return this;
        }

        /**
         * Sets the {@code usageCycleStart} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageCycleStart(String value) {
            this.usageCycleStart = WireJson.trackNull(this.$explicitNulls, "usageCycleStart", value);
            return this;
        }

        /**
         * Sets the {@code usageResetOn} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageResetOn(String value) {
            this.usageResetOn = WireJson.trackNull(this.$explicitNulls, "usageResetOn", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public M365QuotaSnapshot build() {
            return new M365QuotaSnapshot(source, service, accessState, capacityState, hasQuota, reason, entitledQuantity, availableQuantity, usageState, usageUnit, usageScope, consumedQuantity,
                    usageQueriedAt, usageCycleStart, usageResetOn,
                    WireJson.explicitNulls($explicitNulls::contains, "source", "service", "accessState", "capacityState", "hasQuota", "reason", "entitledQuantity", "availableQuantity", "usageState", "usageUnit", "usageScope", "consumedQuantity", "usageQueriedAt", "usageCycleStart", "usageResetOn"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, source == null ? "source" : null, service == null ? "service" : null, accessState == null ? "accessState" : null,
                capacityState == null ? "capacityState" : null, hasQuota == null ? "hasQuota" : null, reason == null ? "reason" : null, entitledQuantity == null ? "entitledQuantity" : null,
                availableQuantity == null ? "availableQuantity" : null, usageState == null ? "usageState" : null, usageUnit == null ? "usageUnit" : null, usageScope == null ? "usageScope" : null,
                consumedQuantity == null ? "consumedQuantity" : null, usageQueriedAt == null ? "usageQueriedAt" : null, usageCycleStart == null ? "usageCycleStart" : null,
                usageResetOn == null ? "usageResetOn" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<M365QuotaSnapshot> {
        @Override
        public M365QuotaSnapshot deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, M365QuotaSnapshot.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "source", "service", "accessState", "capacityState", "hasQuota", "reason", "entitledQuantity", "availableQuantity", "usageState", "usageUnit", "usageScope", "consumedQuantity", "usageQueriedAt", "usageCycleStart", "usageResetOn");
            return new M365QuotaSnapshot(WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "service", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "accessState", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "capacityState", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "hasQuota", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "reason", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "entitledQuantity", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "availableQuantity", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "usageState", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "usageUnit", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "usageScope", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "consumedQuantity", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "usageQueriedAt", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "usageCycleStart", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "usageResetOn", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

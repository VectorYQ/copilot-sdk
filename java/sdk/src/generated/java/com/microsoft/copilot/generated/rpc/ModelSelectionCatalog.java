/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.List;

/**
 * Immutable catalog and runtime selection facts, without discovery or Auto resolution.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelSelectionCatalog(
    /** Whether discovery loaded a cache or a provider registered catalog models. */
    @JsonProperty("ready") Boolean ready,
    /** All cached source candidates followed by registered candidates, in stable source order.
Membership identifies merge survivors before selection policy; category indices identify admitted entries. */
    @JsonProperty("models") List<ModelSelectionCatalogEntry> models,
    /** Available standard model indices into models, in runtime preference order. */
    @JsonProperty("available") List<Long> available,
    /** Available custom model indices into models. */
    @JsonProperty("customModels") List<Long> customModels,
    /** Invalid custom model indices into models. */
    @JsonProperty("invalidCustomModels") List<Long> invalidCustomModels,
    /** Models that require enablement or administrator policy changes. */
    @JsonProperty("policyBlocked") List<ModelSelectionCatalogUnavailable> policyBlocked,
    /** Models unavailable under the current subscription. */
    @JsonProperty("subscriptionUnavailable") List<ModelSelectionCatalogUnavailable> subscriptionUnavailable,
    /** Runtime catalog default identity, independent of the current selection. */
    @JsonProperty("defaultModelId") String defaultModelId,
    /** Managed model identity after catalog alias resolution. */
    @JsonProperty("managedModelId") String managedModelId,
    /** Whether the account uses token billing. */
    @JsonProperty("tokenBasedBilling") Boolean tokenBasedBilling,
    /** Authenticated billing identity, unknown for offline or provider-only sessions. */
    @JsonProperty("billingIdentity") ModelSelectionBillingIdentity billingIdentity,
    /** Whether this account can upgrade its subscription. */
    @JsonProperty("canUpgradePlan") Boolean canUpgradePlan,
    /** Normalized account plan tier. */
    @JsonProperty("planTier") String planTier,
    /** Account settings URL, without credentials. */
    @JsonProperty("settingsLink") String settingsLink,
    /** Whether Auto is available under the current cached account and catalog facts. */
    @JsonProperty("autoAvailable") Boolean autoAvailable,
    /** Live resolved discount, or catalog hint only before live billing resolves. */
    @JsonProperty("autoDiscountPercent") Double autoDiscountPercent,
    /** Whether the runtime permits dynamic Auto tiers. */
    @JsonProperty("dynamicAutoTiers") Boolean dynamicAutoTiers,
    /** Cached service Auto tiers, when discovery supplied them. */
    @JsonProperty("autoTierMetadata") AutoTierMetadata autoTierMetadata
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelSelectionCatalog {}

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
        private Boolean ready;
        private List<ModelSelectionCatalogEntry> models;
        private List<Long> available;
        private List<Long> customModels;
        private List<Long> invalidCustomModels;
        private List<ModelSelectionCatalogUnavailable> policyBlocked;
        private List<ModelSelectionCatalogUnavailable> subscriptionUnavailable;
        private String defaultModelId;
        private String managedModelId;
        private Boolean tokenBasedBilling;
        private ModelSelectionBillingIdentity billingIdentity;
        private Boolean canUpgradePlan;
        private String planTier;
        private String settingsLink;
        private Boolean autoAvailable;
        private Double autoDiscountPercent;
        private Boolean dynamicAutoTiers;
        private AutoTierMetadata autoTierMetadata;

        /**
         * Sets the {@code ready} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ready(Boolean value) {
            this.ready = value;
            return this;
        }

        /**
         * Sets the {@code models} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder models(List<ModelSelectionCatalogEntry> value) {
            this.models = value;
            return this;
        }

        /**
         * Sets the {@code available} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder available(List<Long> value) {
            this.available = value;
            return this;
        }

        /**
         * Sets the {@code customModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder customModels(List<Long> value) {
            this.customModels = value;
            return this;
        }

        /**
         * Sets the {@code invalidCustomModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder invalidCustomModels(List<Long> value) {
            this.invalidCustomModels = value;
            return this;
        }

        /**
         * Sets the {@code policyBlocked} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyBlocked(List<ModelSelectionCatalogUnavailable> value) {
            this.policyBlocked = value;
            return this;
        }

        /**
         * Sets the {@code subscriptionUnavailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder subscriptionUnavailable(List<ModelSelectionCatalogUnavailable> value) {
            this.subscriptionUnavailable = value;
            return this;
        }

        /**
         * Sets the {@code defaultModelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder defaultModelId(String value) {
            this.defaultModelId = value;
            return this;
        }

        /**
         * Sets the {@code managedModelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedModelId(String value) {
            this.managedModelId = value;
            return this;
        }

        /**
         * Sets the {@code tokenBasedBilling} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder tokenBasedBilling(Boolean value) {
            this.tokenBasedBilling = value;
            return this;
        }

        /**
         * Sets the {@code billingIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder billingIdentity(ModelSelectionBillingIdentity value) {
            this.billingIdentity = value;
            return this;
        }

        /**
         * Sets the {@code canUpgradePlan} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder canUpgradePlan(Boolean value) {
            this.canUpgradePlan = value;
            return this;
        }

        /**
         * Sets the {@code planTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder planTier(String value) {
            this.planTier = value;
            return this;
        }

        /**
         * Sets the {@code settingsLink} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settingsLink(String value) {
            this.settingsLink = value;
            return this;
        }

        /**
         * Sets the {@code autoAvailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder autoAvailable(Boolean value) {
            this.autoAvailable = value;
            return this;
        }

        /**
         * Sets the {@code autoDiscountPercent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder autoDiscountPercent(Double value) {
            this.autoDiscountPercent = value;
            return this;
        }

        /**
         * Sets the {@code dynamicAutoTiers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dynamicAutoTiers(Boolean value) {
            this.dynamicAutoTiers = value;
            return this;
        }

        /**
         * Sets the {@code autoTierMetadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder autoTierMetadata(AutoTierMetadata value) {
            this.autoTierMetadata = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelSelectionCatalog build() {
            if (ready == null) throw new IllegalStateException("Missing required property: ready");
            if (models == null) throw new IllegalStateException("Missing required property: models");
            if (available == null) throw new IllegalStateException("Missing required property: available");
            if (customModels == null) throw new IllegalStateException("Missing required property: customModels");
            if (invalidCustomModels == null) throw new IllegalStateException("Missing required property: invalidCustomModels");
            if (policyBlocked == null) throw new IllegalStateException("Missing required property: policyBlocked");
            if (subscriptionUnavailable == null) throw new IllegalStateException("Missing required property: subscriptionUnavailable");
            if (tokenBasedBilling == null) throw new IllegalStateException("Missing required property: tokenBasedBilling");
            if (billingIdentity == null) throw new IllegalStateException("Missing required property: billingIdentity");
            if (canUpgradePlan == null) throw new IllegalStateException("Missing required property: canUpgradePlan");
            if (planTier == null) throw new IllegalStateException("Missing required property: planTier");
            if (autoAvailable == null) throw new IllegalStateException("Missing required property: autoAvailable");
            if (dynamicAutoTiers == null) throw new IllegalStateException("Missing required property: dynamicAutoTiers");
            return new ModelSelectionCatalog(ready, models, available, customModels, invalidCustomModels, policyBlocked, subscriptionUnavailable, defaultModelId, managedModelId, tokenBasedBilling, billingIdentity, canUpgradePlan, planTier, settingsLink, autoAvailable, autoDiscountPercent, dynamicAutoTiers, autoTierMetadata);
        }
    }
}

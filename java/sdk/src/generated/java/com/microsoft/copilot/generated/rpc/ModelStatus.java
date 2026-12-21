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
import javax.annotation.processing.Generated;

/**
 * The session's model selection and the display facts derived from it.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelStatus(
    /** False while the session's model catalog is not loaded yet. */
    @JsonProperty("ready") Boolean ready,
    /** Error text when a configured provider offers no supported model. */
    @JsonProperty("missingModelMessage") String missingModelMessage,
    /** Selected model identifier. */
    @JsonProperty("selectedModel") String selectedModel,
    /** Provider of the selected model. */
    @JsonProperty("selectedProviderId") String selectedProviderId,
    /** Whether the selected model is Auto. */
    @JsonProperty("isAuto") Boolean isAuto,
    /** Committed Auto tier. Omitted for provider-default routing. */
    @JsonProperty("autoTier") String autoTier,
    /** Requested Auto tier that a later turn commits. */
    @JsonProperty("pendingAutoTier") String pendingAutoTier,
    /** Reasoning effort of the selection. */
    @JsonProperty("reasoningEffort") String reasoningEffort,
    /** Context tier of the selection. */
    @JsonProperty("contextTier") String contextTier,
    /** Model label for a status line, empty when no model is selected. */
    @JsonProperty("modelDisplay") String modelDisplay,
    /** One-time warning when the requested model was replaced. */
    @JsonProperty("fallbackMessage") String fallbackMessage,
    /** One-time warning when the requested reasoning effort was rejected. */
    @JsonProperty("invalidReasoningEffortMessage") String invalidReasoningEffortMessage,
    /** Model that Auto routed to. */
    @JsonProperty("autoModeResolvedModel") String autoModeResolvedModel,
    /** Rounded Auto discount percent from live billing. */
    @JsonProperty("autoModeDiscountPercent") Double autoModeDiscountPercent,
    /** Unrounded fractional Auto discount from live billing, never a catalog fallback. */
    @JsonProperty("autoModeDiscountRate") Double autoModeDiscountRate,
    /** Whether live Auto billing resolved for the current account, also without a discount. */
    @JsonProperty("autoModeDiscountResolved") Boolean autoModeDiscountResolved,
    /** Fingerprint of the billing account, stable across token refreshes. */
    @JsonProperty("autoModeBillingAuthIdentity") String autoModeBillingAuthIdentity,
    /** Whether the Auto billing lookup failed. */
    @JsonProperty("autoModeDiscountLookupFailed") Boolean autoModeDiscountLookupFailed,
    /** Whether the account can select Auto. */
    @JsonProperty("autoModeAvailable") Boolean autoModeAvailable
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelStatus {}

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
        private Boolean ready;
        private String missingModelMessage;
        private String selectedModel;
        private String selectedProviderId;
        private Boolean isAuto;
        private String autoTier;
        private String pendingAutoTier;
        private String reasoningEffort;
        private String contextTier;
        private String modelDisplay;
        private String fallbackMessage;
        private String invalidReasoningEffortMessage;
        private String autoModeResolvedModel;
        private Double autoModeDiscountPercent;
        private Double autoModeDiscountRate;
        private Boolean autoModeDiscountResolved;
        private String autoModeBillingAuthIdentity;
        private Boolean autoModeDiscountLookupFailed;
        private Boolean autoModeAvailable;

        /**
         * Sets the {@code ready} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ready(Boolean value) {
            this.ready = value;
            return this;
        }

        /**
         * Sets the {@code missingModelMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder missingModelMessage(String value) {
            this.missingModelMessage = value;
            return this;
        }

        /**
         * Sets the {@code selectedModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder selectedModel(String value) {
            this.selectedModel = value;
            return this;
        }

        /**
         * Sets the {@code selectedProviderId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder selectedProviderId(String value) {
            this.selectedProviderId = value;
            return this;
        }

        /**
         * Sets the {@code isAuto} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isAuto(Boolean value) {
            this.isAuto = value;
            return this;
        }

        /**
         * Sets the {@code autoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoTier(String value) {
            this.autoTier = value;
            return this;
        }

        /**
         * Sets the {@code pendingAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pendingAutoTier(String value) {
            this.pendingAutoTier = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reasoningEffort(String value) {
            this.reasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code contextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder contextTier(String value) {
            this.contextTier = value;
            return this;
        }

        /**
         * Sets the {@code modelDisplay} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelDisplay(String value) {
            this.modelDisplay = value;
            return this;
        }

        /**
         * Sets the {@code fallbackMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fallbackMessage(String value) {
            this.fallbackMessage = value;
            return this;
        }

        /**
         * Sets the {@code invalidReasoningEffortMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder invalidReasoningEffortMessage(String value) {
            this.invalidReasoningEffortMessage = value;
            return this;
        }

        /**
         * Sets the {@code autoModeResolvedModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeResolvedModel(String value) {
            this.autoModeResolvedModel = value;
            return this;
        }

        /**
         * Sets the {@code autoModeDiscountPercent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeDiscountPercent(Double value) {
            this.autoModeDiscountPercent = value;
            return this;
        }

        /**
         * Sets the {@code autoModeDiscountRate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeDiscountRate(Double value) {
            this.autoModeDiscountRate = value;
            return this;
        }

        /**
         * Sets the {@code autoModeDiscountResolved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeDiscountResolved(Boolean value) {
            this.autoModeDiscountResolved = value;
            return this;
        }

        /**
         * Sets the {@code autoModeBillingAuthIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeBillingAuthIdentity(String value) {
            this.autoModeBillingAuthIdentity = value;
            return this;
        }

        /**
         * Sets the {@code autoModeDiscountLookupFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeDiscountLookupFailed(Boolean value) {
            this.autoModeDiscountLookupFailed = value;
            return this;
        }

        /**
         * Sets the {@code autoModeAvailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoModeAvailable(Boolean value) {
            this.autoModeAvailable = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelStatus build() {
            if (ready == null) throw new IllegalStateException("Missing required property: ready");
            if (isAuto == null) throw new IllegalStateException("Missing required property: isAuto");
            if (modelDisplay == null) throw new IllegalStateException("Missing required property: modelDisplay");
            if (autoModeDiscountResolved == null) throw new IllegalStateException("Missing required property: autoModeDiscountResolved");
            if (autoModeDiscountLookupFailed == null) throw new IllegalStateException("Missing required property: autoModeDiscountLookupFailed");
            if (autoModeAvailable == null) throw new IllegalStateException("Missing required property: autoModeAvailable");
            return new ModelStatus(ready, missingModelMessage, selectedModel, selectedProviderId, isAuto, autoTier, pendingAutoTier, reasoningEffort, contextTier, modelDisplay, fallbackMessage, invalidReasoningEffortMessage, autoModeResolvedModel, autoModeDiscountPercent, autoModeDiscountRate, autoModeDiscountResolved, autoModeBillingAuthIdentity, autoModeDiscountLookupFailed, autoModeAvailable);
        }
    }
}

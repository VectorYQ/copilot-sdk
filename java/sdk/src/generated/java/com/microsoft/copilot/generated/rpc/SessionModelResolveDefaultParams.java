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
 * Host inputs for resolving the default model without retaining an agent's selection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelResolveDefaultParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Original local attachment, supplied only by the trusted CLI bridge. */
    @JsonProperty("attachId") Long attachId,
    /** Settings paths and host environment, read afresh for this request. */
    @JsonProperty("settingsContext") ModelPickerSettingsContext settingsContext,
    /** Explicit command-line selection, when present. */
    @JsonProperty("cliModel") String cliModel,
    /** The caller's exact catalog snapshot, in its original order.
An unavailable catalog must be an empty array, not a cached session catalog. */
    @JsonProperty("models") List<ModelDefaultResolutionCatalogEntry> models,
    /** Staff status captured by the host. Missing status means false. */
    @JsonProperty("isStaff") Boolean isStaff,
    /** Whether the session currently permits Auto as a fallback. */
    @JsonProperty("autoAvailable") Boolean autoAvailable,
    /** The host's current GPT-default experiment evaluation. */
    @JsonProperty("gptDefaultEnabled") Boolean gptDefaultEnabled
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionModelResolveDefaultParams {}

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
        private String sessionId;
        private Long attachId;
        private ModelPickerSettingsContext settingsContext;
        private String cliModel;
        private List<ModelDefaultResolutionCatalogEntry> models;
        private Boolean isStaff;
        private Boolean autoAvailable;
        private Boolean gptDefaultEnabled;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code attachId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder attachId(Long value) {
            this.attachId = value;
            return this;
        }

        /**
         * Sets the {@code settingsContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settingsContext(ModelPickerSettingsContext value) {
            this.settingsContext = value;
            return this;
        }

        /**
         * Sets the {@code cliModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliModel(String value) {
            this.cliModel = value;
            return this;
        }

        /**
         * Sets the {@code models} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder models(List<ModelDefaultResolutionCatalogEntry> value) {
            this.models = value;
            return this;
        }

        /**
         * Sets the {@code isStaff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isStaff(Boolean value) {
            this.isStaff = value;
            return this;
        }

        /**
         * Sets the {@code autoAvailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoAvailable(Boolean value) {
            this.autoAvailable = value;
            return this;
        }

        /**
         * Sets the {@code gptDefaultEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder gptDefaultEnabled(Boolean value) {
            this.gptDefaultEnabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelResolveDefaultParams build() {
            if (settingsContext == null) throw new IllegalStateException("Missing required property: settingsContext");
            if (models == null) throw new IllegalStateException("Missing required property: models");
            if (autoAvailable == null) throw new IllegalStateException("Missing required property: autoAvailable");
            if (gptDefaultEnabled == null) throw new IllegalStateException("Missing required property: gptDefaultEnabled");
            return new SessionModelResolveDefaultParams(sessionId, attachId, settingsContext, cliModel, models, isStaff, autoAvailable, gptDefaultEnabled);
        }
    }
}

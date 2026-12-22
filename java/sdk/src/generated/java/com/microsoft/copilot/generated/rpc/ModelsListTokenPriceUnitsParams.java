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
 * Request parameters for the {@code models.listTokenPriceUnits} RPC method.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ModelsListTokenPriceUnitsParams(
    /** Opaque account identifier returned by `account.getAllUsers`. When omitted, the current account is used. */
    @JsonProperty("selectionId") String selectionId,
    /** GitHub token accepted for compatibility with existing SDK clients. When provided, resolves this token instead of using the current account. */
    @JsonProperty("gitHubToken") String gitHubToken,
    /** When true, replaces the display names of preview and hidden models with `Hidden Model N`, and masks their promotion and data-retention text. Model ids are unchanged. */
    @JsonProperty("streamerMode") Boolean streamerMode,
    /** When true, also lists the utility models the runtime recognizes, which the model picker hides, after the picker models and most preferred first, and marks every utility model with `utility: true`. A session on a utility model sends every request as background work, so hosts can run work such as titles or summaries in one. When omitted or false, the list is unchanged. */
    @JsonProperty("includeUtilityModels") Boolean includeUtilityModels
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ModelsListTokenPriceUnitsParams {}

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
        private String selectionId;
        private String gitHubToken;
        private Boolean streamerMode;
        private Boolean includeUtilityModels;

        /**
         * Sets the {@code selectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selectionId(String value) {
            this.selectionId = value;
            return this;
        }

        /**
         * Sets the {@code gitHubToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubToken(String value) {
            this.gitHubToken = value;
            return this;
        }

        /**
         * Sets the {@code streamerMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder streamerMode(Boolean value) {
            this.streamerMode = value;
            return this;
        }

        /**
         * Sets the {@code includeUtilityModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeUtilityModels(Boolean value) {
            this.includeUtilityModels = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelsListTokenPriceUnitsParams build() {
            return new ModelsListTokenPriceUnitsParams(selectionId, gitHubToken, streamerMode, includeUtilityModels);
        }
    }
}

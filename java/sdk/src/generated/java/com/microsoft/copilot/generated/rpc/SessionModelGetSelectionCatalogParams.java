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
 * Exclusions applied to a cache-only selection catalog read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelGetSelectionCatalogParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Selection exclusions after the cached/registered merge. Bare IDs match all providers.
JSON [providerId, modelId] keys match one provider; null matches no provider. */
    @JsonProperty("excludedModelIds") List<String> excludedModelIds,
    /** Azure registry names excluded from each raw source before the cached/registered merge.
The predicate applies on every read, including newly cached or registered sources. */
    @JsonProperty("excludedAzureRegistries") List<String> excludedAzureRegistries,
    /** Model kinds excluded after merge: fusion and routing. Other values have no effect. */
    @JsonProperty("excludedModelKinds") List<String> excludedModelKinds,
    /** Excludes Fusion identities offered as enabled, visible tiers by dynamic Auto metadata. */
    @JsonProperty("excludeAutoTierModels") Boolean excludeAutoTierModels
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionModelGetSelectionCatalogParams {}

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
        private String sessionId;
        private List<String> excludedModelIds;
        private List<String> excludedAzureRegistries;
        private List<String> excludedModelKinds;
        private Boolean excludeAutoTierModels;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code excludedModelIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludedModelIds(List<String> value) {
            this.excludedModelIds = value;
            return this;
        }

        /**
         * Sets the {@code excludedAzureRegistries} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludedAzureRegistries(List<String> value) {
            this.excludedAzureRegistries = value;
            return this;
        }

        /**
         * Sets the {@code excludedModelKinds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludedModelKinds(List<String> value) {
            this.excludedModelKinds = value;
            return this;
        }

        /**
         * Sets the {@code excludeAutoTierModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludeAutoTierModels(Boolean value) {
            this.excludeAutoTierModels = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelGetSelectionCatalogParams build() {
            return new SessionModelGetSelectionCatalogParams(sessionId, excludedModelIds, excludedAzureRegistries, excludedModelKinds, excludeAutoTierModels);
        }
    }
}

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
 * Options for one model-list refresh.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchRefreshParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId,
    /** Bypass the session's model-list cache. */
    @JsonProperty("skipCache") Boolean skipCache,
    /** Opaque account selection that must own the catalog. The runtime waits for that
account's credentials and retries a catalog that belongs to another account. */
    @JsonProperty("expectedSelectionId") String expectedSelectionId,
    /** Keep the last successful catalog when this refresh fails. The default is false. */
    @JsonProperty("preserveExistingOnFailure") Boolean preserveExistingOnFailure
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionModelListWatchRefreshParams {}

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
        private String watchId;
        private Boolean skipCache;
        private String expectedSelectionId;
        private Boolean preserveExistingOnFailure;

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
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Sets the {@code skipCache} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skipCache(Boolean value) {
            this.skipCache = value;
            return this;
        }

        /**
         * Sets the {@code expectedSelectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expectedSelectionId(String value) {
            this.expectedSelectionId = value;
            return this;
        }

        /**
         * Sets the {@code preserveExistingOnFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder preserveExistingOnFailure(Boolean value) {
            this.preserveExistingOnFailure = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchRefreshParams build() {
            if (watchId == null) throw new IllegalStateException("Missing required property: watchId");
            if (skipCache == null) throw new IllegalStateException("Missing required property: skipCache");
            return new SessionModelListWatchRefreshParams(sessionId, watchId, skipCache, expectedSelectionId, preserveExistingOnFailure);
        }
    }
}

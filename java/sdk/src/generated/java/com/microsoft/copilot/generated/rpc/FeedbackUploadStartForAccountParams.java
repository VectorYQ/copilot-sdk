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
 * Fresh consent to upload one saved CLI feedback archive with one saved GitHub.com account of this connection's original account owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadStartForAccountParams(
    /** Path of the saved gzip-compressed tar archive to upload. The runtime never deletes it. */
    @JsonProperty("archivePath") String archivePath,
    /** Opaque credential selector returned by account.getAllUsers. */
    @JsonProperty("selectionId") String selectionId,
    /** True only after the user has reviewed and affirmatively accepted the upload disclosure. */
    @JsonProperty("affirmativeConsent") Boolean affirmativeConsent
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    FeedbackUploadStartForAccountParams {}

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
        private String archivePath;
        private String selectionId;
        private Boolean affirmativeConsent;

        /**
         * Sets the {@code archivePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder archivePath(String value) {
            this.archivePath = value;
            return this;
        }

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
         * Sets the {@code affirmativeConsent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder affirmativeConsent(Boolean value) {
            this.affirmativeConsent = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadStartForAccountParams build() {
            if (archivePath == null) throw new IllegalStateException("Missing required property: archivePath");
            if (selectionId == null) throw new IllegalStateException("Missing required property: selectionId");
            if (affirmativeConsent == null) throw new IllegalStateException("Missing required property: affirmativeConsent");
            return new FeedbackUploadStartForAccountParams(archivePath, selectionId, affirmativeConsent);
        }
    }
}

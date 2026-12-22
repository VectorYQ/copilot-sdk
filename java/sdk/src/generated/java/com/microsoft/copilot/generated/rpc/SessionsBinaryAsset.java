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
import java.util.Map;

/**
 * A content-addressed binary asset with its bytes.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionsBinaryAsset(
    /** Content-addressed id of the asset (e.g. "sha256:..."). */
    @JsonProperty("assetId") String assetId,
    /** Binary asset type discriminator: "image" for images and "resource" otherwise. */
    @JsonProperty("type") SessionsBinaryAssetType type,
    /** MIME type of the asset. */
    @JsonProperty("mimeType") String mimeType,
    /** Decoded byte length of the asset. */
    @JsonProperty("byteLength") Long byteLength,
    /** Base64-encoded asset bytes. */
    @JsonProperty("data") String data,
    /** Human-readable description recorded with the asset. */
    @JsonProperty("description") String description,
    /** Metadata recorded with the asset by its producing tool. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("metadata") Map<String, Object> metadata
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionsBinaryAsset {}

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
        private String assetId;
        private SessionsBinaryAssetType type;
        private String mimeType;
        private Long byteLength;
        private String data;
        private String description;
        private Map<String, Object> metadata;

        /**
         * Sets the {@code assetId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder assetId(String value) {
            this.assetId = value;
            return this;
        }

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(SessionsBinaryAssetType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code mimeType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mimeType(String value) {
            this.mimeType = value;
            return this;
        }

        /**
         * Sets the {@code byteLength} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder byteLength(Long value) {
            this.byteLength = value;
            return this;
        }

        /**
         * Sets the {@code data} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder data(String value) {
            this.data = value;
            return this;
        }

        /**
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code metadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder metadata(Map<String, Object> value) {
            this.metadata = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsBinaryAsset build() {
            if (assetId == null) throw new IllegalStateException("Missing required property: assetId");
            if (type == null) throw new IllegalStateException("Missing required property: type");
            if (mimeType == null) throw new IllegalStateException("Missing required property: mimeType");
            if (byteLength == null) throw new IllegalStateException("Missing required property: byteLength");
            if (data == null) throw new IllegalStateException("Missing required property: data");
            return new SessionsBinaryAsset(assetId, type, mimeType, byteLength, data, description, metadata);
        }
    }
}

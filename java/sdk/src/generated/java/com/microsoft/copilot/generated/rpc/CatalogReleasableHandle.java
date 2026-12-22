/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * One unconsumed search candidate or installation plan to discard.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CatalogReleasableHandle(
    /** Kind of disposable handle. Selection references require catalog.select instead. */
    @JsonProperty("kind") CatalogReleasableHandleKind kind,
    /** Opaque handle returned by a catalog search or installation plan. Never log this value. */
    @JsonProperty("handle") String handle
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CatalogReleasableHandle {}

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
        private CatalogReleasableHandleKind kind;
        private String handle;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(CatalogReleasableHandleKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code handle} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder handle(String value) {
            this.handle = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CatalogReleasableHandle build() {
            if (kind == null) throw new IllegalStateException("Missing required property: kind");
            if (handle == null) throw new IllegalStateException("Missing required property: handle");
            return new CatalogReleasableHandle(kind, handle);
        }
    }

    @Override
    public String toString() {
        return "CatalogReleasableHandle[kind=" + kind + ", handle=" + (handle == null ? null : "<redacted>") + "]";
    }
}

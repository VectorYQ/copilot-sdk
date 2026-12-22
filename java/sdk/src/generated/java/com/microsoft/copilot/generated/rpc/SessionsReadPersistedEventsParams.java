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
 * Pagination options for reading an inactive or active local session's persisted event journal.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionsReadPersistedEventsParams(
    /** Session ID whose persisted event journal should be read. */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque, process-local, single-use cursor returned by the previous persisted-event read. Omit on the first call and issue continuations sequentially; reusing the same cursor returns an expired terminal page. */
    @JsonProperty("cursor") String cursor,
    /** Maximum number of independently returnable events in this batch (1–1000, default 200). A recorded built-in ask_user response, its direct durable session.binary_asset children, and intervening ancestry-transparent receipts stay in one chronological reconstruction unit, so this count and the soft 1 MiB serialized event-array budget may be exceeded when that unit is the page's first item. Other pages may contain fewer events to preserve the unit or stay within the byte budget; one other oversized event is returned alone to guarantee progress. */
    @JsonProperty("max") Long max,
    /** Direction to page through persisted history. Forward starts at the beginning; backward starts with the newest events. Events in each page remain chronological. This selects the initial read only; a continuation always uses the direction bound into its cursor. */
    @JsonProperty("direction") EventsReadDirection direction,
    /** How to present binary data that events reference by assetId. 'resolve' (default) inlines each reference's base64 data. 'keep' returns binaryResultsForLlm entries and user.message blob attachments as references with assetId, mimeType and byteLength but no data, without loading the asset bytes; read each asset's bytes with sessions.readBinaryAsset. With 'keep', a recorded built-in ask_user response is returned without its session.binary_asset children: its images remain referenced by the tool.execution_complete that follows it. Each page applies the value passed with it, including continuations. */
    @CopilotExperimental
    @JsonProperty("binaryReferences") EventsBinaryReferences binaryReferences
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionsReadPersistedEventsParams {}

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
        private String cursor;
        private Long max;
        private EventsReadDirection direction;
        private EventsBinaryReferences binaryReferences;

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
         * Sets the {@code cursor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cursor(String value) {
            this.cursor = value;
            return this;
        }

        /**
         * Sets the {@code max} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder max(Long value) {
            this.max = value;
            return this;
        }

        /**
         * Sets the {@code direction} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder direction(EventsReadDirection value) {
            this.direction = value;
            return this;
        }

        /**
         * Sets the {@code binaryReferences} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder binaryReferences(EventsBinaryReferences value) {
            this.binaryReferences = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsReadPersistedEventsParams build() {
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            return new SessionsReadPersistedEventsParams(sessionId, cursor, max, direction, binaryReferences);
        }
    }
}

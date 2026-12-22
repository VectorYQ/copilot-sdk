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
 * Replaces or clears quoted user messages from another session that the owning host authenticates as the user's own, verbatim and oldest first. At most 8 non-blank messages totaling at most 16,384 characters; an empty array clears active delegated user messages. The revision advances monotonically from 1 through 2^53 - 1.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record DelegatedUserMessagesUpdate(
    /** Monotonically increasing host-issued revision, from 1 to 2^53 - 1 so every SDK represents it exactly. */
    @JsonProperty("revision") Long revision,
    /** Verbatim user messages from a delegating session, oldest first (at most 8 non-blank messages, 16,384 characters total), or an empty array to clear active quotes. Never include text an agent, tool, or file wrote. */
    @JsonProperty("messages") List<String> messages
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public DelegatedUserMessagesUpdate {}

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
        private Long revision;
        private List<String> messages;

        /**
         * Sets the {@code revision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder revision(Long value) {
            this.revision = value;
            return this;
        }

        /**
         * Sets the {@code messages} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder messages(List<String> value) {
            this.messages = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public DelegatedUserMessagesUpdate build() {
            if (revision == null) throw new IllegalStateException("Missing required property: revision");
            if (messages == null) throw new IllegalStateException("Missing required property: messages");
            return new DelegatedUserMessagesUpdate(revision, messages);
        }
    }
}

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
 * Service-identified Copilot license owner requiring SSO. An ID alone does not identify a browser authorization URL.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ConnectorSsoOwner(
    /** Whether the Copilot license owner is an organization or an enterprise. */
    @JsonProperty("type") ConnectorSsoOwnerType type,
    /** GitHub database ID of the Copilot license owner. */
    @JsonProperty("id") Long id,
    /** Owner login or slug, when supplied by the service; never inferred from organization membership. */
    @JsonProperty("login") String login
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ConnectorSsoOwner {}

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
        private ConnectorSsoOwnerType type;
        private Long id;
        private String login;

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(ConnectorSsoOwnerType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(Long value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code login} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder login(String value) {
            this.login = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectorSsoOwner build() {
            if (type == null) throw new IllegalStateException("Missing required property: type");
            if (id == null) throw new IllegalStateException("Missing required property: id");
            return new ConnectorSsoOwner(type, id, login);
        }
    }
}

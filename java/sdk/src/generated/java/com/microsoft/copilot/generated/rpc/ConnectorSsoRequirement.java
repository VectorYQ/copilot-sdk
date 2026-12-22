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
 * Account-targeted single sign-on (SSO) authorization required by the Connector service. The selected credential is valid but not authorized for the SSO enforced by the organization or enterprise that provides Copilot access; reconnecting a Connector cannot satisfy it. Connectors stay unavailable until the credential is authorized for SSO and Connectors are refreshed.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ConnectorSsoRequirement(
    /** Exact opaque account selection that made the Connector request. */
    @JsonProperty("accountId") String accountId,
    /** Validated HTTPS GitHub URL where the user can authorize the credential for SSO, when the service supplied one. */
    @JsonProperty("ssoUrl") String ssoUrl,
    /** Organization or enterprise providing Copilot, only when identified by the service. */
    @JsonProperty("owner") ConnectorSsoOwner owner,
    /** Recovery required for the selected credential; individual Connector consent cannot satisfy it. */
    @JsonProperty("recovery") ConnectorSsoRecovery recovery
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ConnectorSsoRequirement {}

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
        private String accountId;
        private String ssoUrl;
        private ConnectorSsoOwner owner;
        private ConnectorSsoRecovery recovery;

        /**
         * Sets the {@code accountId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder accountId(String value) {
            this.accountId = value;
            return this;
        }

        /**
         * Sets the {@code ssoUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ssoUrl(String value) {
            this.ssoUrl = value;
            return this;
        }

        /**
         * Sets the {@code owner} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder owner(ConnectorSsoOwner value) {
            this.owner = value;
            return this;
        }

        /**
         * Sets the {@code recovery} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder recovery(ConnectorSsoRecovery value) {
            this.recovery = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectorSsoRequirement build() {
            if (accountId == null) throw new IllegalStateException("Missing required property: accountId");
            if (recovery == null) throw new IllegalStateException("Missing required property: recovery");
            return new ConnectorSsoRequirement(accountId, ssoUrl, owner, recovery);
        }
    }
}

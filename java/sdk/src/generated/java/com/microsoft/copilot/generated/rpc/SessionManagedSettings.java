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
 * Managed permission settings an SDK host may inject at session startup, including the sandboxed bypass override.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionManagedSettings(
    /** Managed permission policy injected by the SDK host. */
    @JsonProperty("permissions") SessionManagedPermissions permissions,
    /** Permission override for sandboxed execution. Does not configure or enable the sandbox. */
    @JsonProperty("sandbox") SessionManagedSandbox sandbox
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionManagedSettings {}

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
        private SessionManagedPermissions permissions;
        private SessionManagedSandbox sandbox;

        /**
         * Sets the {@code permissions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder permissions(SessionManagedPermissions value) {
            this.permissions = value;
            return this;
        }

        /**
         * Sets the {@code sandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandbox(SessionManagedSandbox value) {
            this.sandbox = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionManagedSettings build() {
            return new SessionManagedSettings(permissions, sandbox);
        }
    }
}

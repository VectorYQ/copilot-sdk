/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * One user-facing notice a Policy Helper reported with a successful result. Diagnostics never change which managed settings apply. Helper-authored text and links are bounded but untrusted; render text as plain text and keep it and links out of host logs, mirrors, and telemetry. Never execute it or add it to model context.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record PolicyHelperDiagnostic(
    /** Stable bounded helper-defined identifier. Not globally unique. */
    @JsonProperty("code") String code,
    /** Bounded helper-authored plain-text explanation. */
    @JsonProperty("message") String message,
    /** Optional bounded helper-authored plain-text recovery guidance. It is explanatory and must not be executed automatically. */
    @JsonProperty("remediation") String remediation,
    /** Helper-requested presentation severity. Known values are warning and info; treat an absent or unknown value as warning. */
    @JsonProperty("severity") String severity,
    /** Optional explicit validated additional-information link. URLs embedded in other text are not links. */
    @JsonProperty("helpLink") PolicyHelperHelpLink helpLink
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public PolicyHelperDiagnostic {}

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
        private String code;
        private String message;
        private String remediation;
        private String severity;
        private PolicyHelperHelpLink helpLink;

        /**
         * Sets the {@code code} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder code(String value) {
            this.code = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Sets the {@code remediation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remediation(String value) {
            this.remediation = value;
            return this;
        }

        /**
         * Sets the {@code severity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder severity(String value) {
            this.severity = value;
            return this;
        }

        /**
         * Sets the {@code helpLink} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder helpLink(PolicyHelperHelpLink value) {
            this.helpLink = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PolicyHelperDiagnostic build() {
            if (code == null) throw new IllegalStateException("Missing required property: code");
            if (message == null) throw new IllegalStateException("Missing required property: message");
            return new PolicyHelperDiagnostic(code, message, remediation, severity, helpLink);
        }
    }
}

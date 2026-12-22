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
 * A whole-file settings replacement guarded by the exact original file text.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsWriteAllIfUnchangedParams(
    /** Settings object that replaces the entire file when the precondition matches. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Object settings,
    /** Exact original file text, including whitespace and comments. A missing file compares as "{}\n". */
    @JsonProperty("expectedFileText") String expectedFileText,
    /** Optional trusted-host context that selects the settings file. Omit it to use the configured host profile. */
    @JsonProperty("context") UserSettingsHostContext context
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsWriteAllIfUnchangedParams {}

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
        private Object settings;
        private boolean $presence0;
        private String expectedFileText;
        private UserSettingsHostContext context;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Object value) {
            this.settings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code expectedFileText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder expectedFileText(String value) {
            this.expectedFileText = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsWriteAllIfUnchangedParams build() {
            if (!$presence0) throw new IllegalStateException("Missing required property: settings");
            if (expectedFileText == null) throw new IllegalStateException("Missing required property: expectedFileText");
            return new UserSettingsWriteAllIfUnchangedParams(settings, expectedFileText, context);
        }
    }
}

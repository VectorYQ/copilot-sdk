/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.List;

/**
 * Where a repository's hooks would load from once the folder is trusted.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsRepoHookSources(
    /** Absolute paths of the hook directories that hold at least one hook file: the conventional `.github/hooks` directory first, then each directory inside the repository that the repository settings list in `hookDirectories`. Empty when the repository settings set `disableAllHooks`. */
    @JsonProperty("directories") List<String> directories,
    /** Whether the repository settings declare hooks inline, in a non-empty `hooks` object. False when the repository settings set `disableAllHooks`. */
    @JsonProperty("hasInlineHooks") Boolean hasInlineHooks
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsRepoHookSources {}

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
        private List<String> directories;
        private Boolean hasInlineHooks;

        /**
         * Sets the {@code directories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder directories(List<String> value) {
            this.directories = value;
            return this;
        }

        /**
         * Sets the {@code hasInlineHooks} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasInlineHooks(Boolean value) {
            this.hasInlineHooks = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsRepoHookSources build() {
            if (directories == null) throw new IllegalStateException("Missing required property: directories");
            if (hasInlineHooks == null) throw new IllegalStateException("Missing required property: hasInlineHooks");
            return new UserSettingsRepoHookSources(directories, hasInlineHooks);
        }
    }
}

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
 * Sparse entry-level add/remove delta for one authored sandbox filesystem path list.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxPathListEdit(
    /** Authored filesystem branch (`common`, `windows`, `linux`, or `macos`) to edit. */
    @JsonProperty("branch") SandboxPathBranch branch,
    /** Filesystem path list key to edit within the target branch. */
    @JsonProperty("list") SandboxPathListKey list,
    /** Literal path entries to remove from the target list. */
    @JsonProperty("remove") List<String> remove,
    /** Literal path entries to append to the target list. */
    @JsonProperty("add") List<String> add
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxPathListEdit {}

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
        private SandboxPathBranch branch;
        private SandboxPathListKey list;
        private List<String> remove;
        private List<String> add;

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(SandboxPathBranch value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code list} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder list(SandboxPathListKey value) {
            this.list = value;
            return this;
        }

        /**
         * Sets the {@code remove} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remove(List<String> value) {
            this.remove = value;
            return this;
        }

        /**
         * Sets the {@code add} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder add(List<String> value) {
            this.add = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxPathListEdit build() {
            if (branch == null) throw new IllegalStateException("Missing required property: branch");
            if (list == null) throw new IllegalStateException("Missing required property: list");
            return new SandboxPathListEdit(branch, list, remove, add);
        }
    }
}

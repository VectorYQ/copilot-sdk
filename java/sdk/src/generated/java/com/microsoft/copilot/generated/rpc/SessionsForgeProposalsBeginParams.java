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
import java.util.Map;

/**
 * Starts an on-demand or automatic Forge proposal generation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsForgeProposalsBeginParams(
    /** Repository and branch that own the new generation. */
    @JsonProperty("scope") ForgeProposalScope scope,
    /** Generation trigger. */
    @JsonProperty("triggerMode") ForgeProposalTriggerMode triggerMode,
    /** Original path-to-content workspace capture. */
    @JsonProperty("workspaceBeforeByPath") Map<String, String> workspaceBeforeByPath,
    /** Exact path-to-base64 workspace capture. An empty map still marks an exact capture. */
    @JsonProperty("workspaceBinaryBeforeByPath") Map<String, String> workspaceBinaryBeforeByPath
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionsForgeProposalsBeginParams {}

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
        private ForgeProposalScope scope;
        private ForgeProposalTriggerMode triggerMode;
        private Map<String, String> workspaceBeforeByPath;
        private Map<String, String> workspaceBinaryBeforeByPath;

        /**
         * Sets the {@code scope} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder scope(ForgeProposalScope value) {
            this.scope = value;
            return this;
        }

        /**
         * Sets the {@code triggerMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder triggerMode(ForgeProposalTriggerMode value) {
            this.triggerMode = value;
            return this;
        }

        /**
         * Sets the {@code workspaceBeforeByPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workspaceBeforeByPath(Map<String, String> value) {
            this.workspaceBeforeByPath = value;
            return this;
        }

        /**
         * Sets the {@code workspaceBinaryBeforeByPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workspaceBinaryBeforeByPath(Map<String, String> value) {
            this.workspaceBinaryBeforeByPath = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsForgeProposalsBeginParams build() {
            if (scope == null) throw new IllegalStateException("Missing required property: scope");
            if (triggerMode == null) throw new IllegalStateException("Missing required property: triggerMode");
            return new SessionsForgeProposalsBeginParams(scope, triggerMode, workspaceBeforeByPath, workspaceBinaryBeforeByPath);
        }
    }
}

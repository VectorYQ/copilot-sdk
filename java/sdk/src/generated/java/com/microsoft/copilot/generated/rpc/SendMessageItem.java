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
 * A message to apply to the session as part of a `session.sendMessages` turn.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SendMessageItem(
    /** User prompt or, for `system` and `developer`, literal nonblank instruction text. */
    @JsonProperty("prompt") String prompt,
    /** Defaults to `user`. Only the owning in-process SDK host can send `system` or
`developer` on supported BYOK routes. These roles use literal `prompt` text,
bypass user prompt hooks, and ignore options other than `lifetime` and `position`. History preserves
their role and position; they are not user inputs or fixed session policy.
OpenAI Responses and Chat Completions routes with inline support send them
in place. Other Chat Completions routes send them as leading system instructions.
Anthropic Messages maps them to system instructions and may move them before
the conversation; Gemini Interactions always moves them there. Moving
instructions can invalidate the prompt cache. */
    @JsonProperty("role") SendMessageRole role,
    /** Defaults to `session`. Only `system` and `developer` messages may use `turn`.
A `turn` instruction stays in every model request of the agent
turn this batch starts, including tool-call iterations and steering that turn
consumes. Compaction keeps `start` instructions before the summary and
keeps other active turn instructions after the summary. It is
removed when that turn ends. It is not recorded in session
events, history, or resumed sessions, and later turns and subagents never see
it. Removing it changes the conversation prefix, so the next turn's prompt
cache diverges where it was. */
    @JsonProperty("lifetime") SendMessageLifetime lifetime,
    /** Only `system` and `developer` messages accept this option. Omitted or `end`
preserves ordered-batch append behavior. `start` requires `lifetime: "turn"`
and places the instruction after the runtime system prefix, before existing
conversation history. Positions use the same pre-batch boundaries and keep
submitted order on each side, including user messages in the appended portion.
Placement happens once before the agent loop, not on each model request.
Provider-format adaptation described by `role` still applies. */
    @JsonProperty("position") SendMessagePosition position,
    /** If provided, this is shown in the timeline instead of `prompt` */
    @JsonProperty("displayPrompt") String displayPrompt,
    /** Optional attachments (files, directories, selections, blobs, GitHub references) to include with this message */
    @JsonProperty("attachments") List<Object> attachments,
    /** If false, this message will not trigger a Premium Request Unit charge. User messages default to billable. */
    @JsonProperty("billable") Boolean billable,
    /** If set, the request will fail if the named tool is not available when this message is among the user messages at the start of the current exchange */
    @JsonProperty("requiredTool") String requiredTool,
    /** Optional provenance tag copied to the resulting user.message event. Must be `user`, `system`, `command-&lt;command-id>` for command-originated messages, `schedule-&lt;numeric-id>` for scheduled prompts, `agent-&lt;agent-id>` for prompts sent by another agent, or `automation-&lt;automation-id>` for turns a host sends on behalf of an automation the user configured. An automation turn defines the session's task like a user message but carries no human authority. */
    @JsonProperty("source") String source
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SendMessageItem {}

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
        private String prompt;
        private SendMessageRole role;
        private SendMessageLifetime lifetime;
        private SendMessagePosition position;
        private String displayPrompt;
        private List<Object> attachments;
        private Boolean billable;
        private String requiredTool;
        private String source;

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code role} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder role(SendMessageRole value) {
            this.role = value;
            return this;
        }

        /**
         * Sets the {@code lifetime} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder lifetime(SendMessageLifetime value) {
            this.lifetime = value;
            return this;
        }

        /**
         * Sets the {@code position} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder position(SendMessagePosition value) {
            this.position = value;
            return this;
        }

        /**
         * Sets the {@code displayPrompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder displayPrompt(String value) {
            this.displayPrompt = value;
            return this;
        }

        /**
         * Sets the {@code attachments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachments(List<Object> value) {
            this.attachments = value;
            return this;
        }

        /**
         * Sets the {@code billable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder billable(Boolean value) {
            this.billable = value;
            return this;
        }

        /**
         * Sets the {@code requiredTool} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder requiredTool(String value) {
            this.requiredTool = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SendMessageItem build() {
            if (prompt == null) throw new IllegalStateException("Missing required property: prompt");
            return new SendMessageItem(prompt, role, lifetime, position, displayPrompt, attachments, billable, requiredTool, source);
        }
    }
}

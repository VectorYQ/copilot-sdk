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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code instructions} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerInstructionsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerInstructionsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Returns the prompt the `init` command runs to author repository instructions. A host offering its own initialize action sends this text so the instructions it produces match the ones the CLI produces. The text is fixed for a build and depends on no configuration, session or repository.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<InstructionsInitPromptResult> getInitPrompt() {
        return caller.invoke("instructions.getInitPrompt", java.util.Map.of(), InstructionsInitPromptResult.class);
    }

    /**
     * Discovers instruction sources across user, repository, and plugin sources.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<InstructionsDiscoverResult> discover(InstructionsDiscoverParams params) {
        return caller.invoke("instructions.discover", params, InstructionsDiscoverResult.class);
    }

    /**
     * Discovers the instruction sources for one caller-named location and returns them in the order the runtime applies them. `discover` answers for a set of project paths and derives the rest of its scope itself; this one instead takes every argument from the caller — the extra directories to scan and whether to descend into nested instruction files — and honors them as given. It also includes instruction directories from trusted repository settings, matching native repository discovery. Use it when the caller knows its own scope and no session exists to derive that scope from, such as a host reporting how many instruction files a directory contributes before any session starts. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ServerInstructionSourceList> discoverRepoSources(InstructionsDiscoverRepoSourcesParams params) {
        return caller.invoke("instructions.discoverRepoSources", params, ServerInstructionSourceList.class);
    }

    /**
     * Returns the canonical files and directories where a client may create custom instructions that the runtime will recognize, including ones that do not exist yet. Repository targets become active once created.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<InstructionsGetDiscoveryPathsResult> getDiscoveryPaths(InstructionsGetDiscoveryPathsParams params) {
        return caller.invoke("instructions.getDiscoveryPaths", params, InstructionsGetDiscoveryPathsResult.class);
    }

    /**
     * Drops the runtime's in-memory cache of discovered custom instructions so the next discovery reads them from disk again. A host calls this after it changes instruction files, or after it trusts a folder whose instructions an earlier discovery skipped, so that a session started afterwards sees the current files instead of a cached earlier answer. The call performs no I/O of its own and removes nothing from disk; it only invalidates, so the cost lands on the next discovery.         Returns once the cache is clear, which is what lets a caller order a session start after it. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> clearCache() {
        return caller.invoke("instructions.clearCache", java.util.Map.of(), Void.class);
    }

}

/**
 * Explicit discovery arguments for one location, supplied by the caller rather than derived from a session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record InstructionsDiscoverRepoSourcesParams(
    /** Repository location to discover. An empty string selects no repository scope; cwdPath can still supply working-directory sources. */
    @JsonProperty("location") String location,
    /** When true, include the sources a command-line host reads. Hosts that are not the CLI omit it. */
    @JsonProperty("isCli") Boolean isCli,
    /** Working directory whose instruction sources should also be included. Omission adds no separate working-directory scope. */
    @JsonProperty("cwdPath") String cwdPath,
    /** Copilot configuration directory for user-level sources. An omitted or empty value uses the server's configuration home. */
    @JsonProperty("configDir") String configDir,
    /** Extra directories to scan alongside instruction directories configured in the runtime environment. */
    @JsonProperty("additionalDirs") List<String> additionalDirs,
    /** When true, also discover instruction files nested below the location. */
    @JsonProperty("enableChildInstructions") Boolean enableChildInstructions
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String location;
        private Boolean isCli;
        private String cwdPath;
        private String configDir;
        private List<String> additionalDirs;
        private Boolean enableChildInstructions;

        /**
         * Sets the {@code location} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder location(String value) {
            this.location = value;
            return this;
        }

        /**
         * Sets the {@code isCli} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isCli(Boolean value) {
            this.isCli = value;
            return this;
        }

        /**
         * Sets the {@code cwdPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwdPath(String value) {
            this.cwdPath = value;
            return this;
        }

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Sets the {@code additionalDirs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalDirs(List<String> value) {
            this.additionalDirs = value;
            return this;
        }

        /**
         * Sets the {@code enableChildInstructions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableChildInstructions(Boolean value) {
            this.enableChildInstructions = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public InstructionsDiscoverRepoSourcesParams build() {
            return new InstructionsDiscoverRepoSourcesParams(WireJson.required(location, "location"), isCli, cwdPath, configDir, additionalDirs, enableChildInstructions);
        }
    }
}

/**
 * The prompt the init command runs.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record InstructionsInitPromptResult(
    /** Prompt text authoring repository instructions. */
    @JsonProperty("prompt") String prompt
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public InstructionsInitPromptResult build() {
            return new InstructionsInitPromptResult(WireJson.required(prompt, "prompt"));
        }
    }
}

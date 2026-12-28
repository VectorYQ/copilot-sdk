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
 * API methods for the {@code git} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerGitApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerGitApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Reads the checked-out branch name, returning an empty string on detached HEAD.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitStringResult> branchName(GitBranchNameParams params) {
        return caller.invoke("git.branchName", params, GitStringResult.class);
    }

    /**
     * Lists configured remote names.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitRemotesResult> remotes(GitRemotesParams params) {
        return caller.invoke("git.remotes", params, GitRemotesResult.class);
    }

    /**
     * Reads a named remote's URL, defaulting to origin.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitStringResult> remoteUrl(GitRemoteUrlParams params) {
        return caller.invoke("git.remoteUrl", params, GitStringResult.class);
    }

    /**
     * Counts staged, unstaged, and untracked changes without submodule changes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitChangeCountsResult> changeCounts(GitChangeCountsParams params) {
        return caller.invoke("git.changeCounts", params, GitChangeCountsResult.class);
    }

    /**
     * Checks whether a local branch exists.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitBooleanResult> branchExists(GitBranchExistsParams params) {
        return caller.invoke("git.branchExists", params, GitBooleanResult.class);
    }

    /**
     * Stages all checkout changes and creates a commit, with normal Git hooks enabled.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitCommitAllResult> commitAll(GitCommitAllParams params) {
        return caller.invoke("git.commitAll", params, GitCommitAllResult.class);
    }

    /**
     * Reads file content from HEAD with a five-megabyte output limit.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitStringResult> readHeadFile(GitReadHeadFileParams params) {
        return caller.invoke("git.readHeadFile", params, GitStringResult.class);
    }

    /**
     * Creates or reuses a named worktree without changing the source checkout.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitPreparedWorktree> createWorktree(GitCreateWorktreeParams params) {
        return caller.invoke("git.createWorktree", params, GitPreparedWorktree.class);
    }

    /**
     * Checks both branch and target-directory collisions using the worktree path template.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitBooleanResult> worktreeNameAvailable(GitWorktreeNameAvailableParams params) {
        return caller.invoke("git.worktreeNameAvailable", params, GitBooleanResult.class);
    }

    /**
     * Discovers a repository root, optionally resolving linked worktrees to the main checkout.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitRootResult> findRoot(GitFindRootParams params) {
        return caller.invoke("git.findRoot", params, GitRootResult.class);
    }

    /**
     * Discovers a root without masking Git access or policy errors; a non-repository returns null.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitOptionalStringResult> findRootChecked(GitFindRootCheckedParams params) {
        return caller.invoke("git.findRootChecked", params, GitOptionalStringResult.class);
    }

    /**
     * Reads the branch identity, including detached@ followed by the short commit hash on detached HEAD.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitOptionalStringResult> currentBranch(GitCurrentBranchParams params) {
        return caller.invoke("git.currentBranch", params, GitOptionalStringResult.class);
    }

    /**
     * Resolves the default branch of a repository remote.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitStringResult> defaultBranch(GitDefaultBranchParams params) {
        return caller.invoke("git.defaultBranch", params, GitStringResult.class);
    }

    /**
     * Classifies repository remotes as GitHub or Azure DevOps, with an explicit no-root fallback.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitRemoteHostDetection> detectRemoteHosts(GitDetectRemoteHostsParams params) {
        return caller.invoke("git.detectRemoteHosts", params, GitRemoteHostDetection.class);
    }

    /**
     * Reads the repository identifier and forge host for a checkout.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitRepoIdentifierResult> repositoryIdentifier(GitRepositoryIdentifierParams params) {
        return caller.invoke("git.repositoryIdentifier", params, GitRepoIdentifierResult.class);
    }

    /**
     * Reads checkout status, preserving failures unless clean fallback is explicitly requested.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitWorkingTreeStatus> workingTreeStatus(GitWorkingTreeStatusParams params) {
        return caller.invoke("git.workingTreeStatus", params, GitWorkingTreeStatus.class);
    }

    /**
     * Summarizes checkout changes with a caller-selected file limit.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitStringResult> worktreeChangeSummary(GitWorktreeChangeSummaryParams params) {
        return caller.invoke("git.worktreeChangeSummary", params, GitStringResult.class);
    }

    /**
     * Checks whether Git accepts a branch name.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitBooleanResult> isValidBranchName(GitIsValidBranchNameParams params) {
        return caller.invoke("git.isValidBranchName", params, GitBooleanResult.class);
    }

    /**
     * Creates a worktree and moves local changes, preserving stash recovery and submodule diagnostics.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitMoveWorktreeResult> moveWorktreeChanges(GitMoveWorktreeChangesParams params) {
        return caller.invoke("git.moveWorktreeChanges", params, GitMoveWorktreeResult.class);
    }

    /**
     * Creates a worktree with collision suffixes and default-branch fallback when requested.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitCreatedWorktree> createWorktreeFromBase(GitCreateWorktreeFromBaseParams params) {
        return caller.invoke("git.createWorktreeFromBase", params, GitCreatedWorktree.class);
    }

    /**
     * Creates or reuses a pull request worktree after fetching its ref.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitPreparedWorktree> createPullRequestWorktree(GitCreatePullRequestWorktreeParams params) {
        return caller.invoke("git.createPullRequestWorktree", params, GitPreparedWorktree.class);
    }

    /**
     * Creates or reuses an issue worktree.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitPreparedWorktree> createIssueWorktree(GitCreateIssueWorktreeParams params) {
        return caller.invoke("git.createIssueWorktree", params, GitPreparedWorktree.class);
    }

    /**
     * Collects bounded checkout diffs, optionally ignoring whitespace-only edits.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitDiffChangesResult> diffChanges(GitDiffChangesParams params) {
        return caller.invoke("git.diffChanges", params, GitDiffChangesResult.class);
    }

    /**
     * Carries persisted trust from a main repository root to a worktree. A trusted subdirectory never grants trust for the full repository.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> inheritWorktreeTrust(GitInheritWorktreeTrustParams params) {
        return caller.invoke("git.inheritWorktreeTrust", params, Void.class);
    }

    /**
     * Switches the checkout to an existing local branch.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> switchBranch(GitSwitchBranchParams params) {
        return caller.invoke("git.switchBranch", params, Void.class);
    }

    /**
     * Creates a branch at HEAD and pushes it with upstream tracking to the selected remote.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> createAndPushBranch(GitCreateAndPushBranchParams params) {
        return caller.invoke("git.createAndPushBranch", params, Void.class);
    }

    /**
     * Reads the remote that the branch checked out in a working tree tracks, as `branch.&lt;name>.remote` configures it. Reports `origin` rather than failing whenever there is no tracking configuration to read — on a detached HEAD, on a branch with no upstream, or when git itself fails — because a caller asking which remote to talk to needs an answer it can act on, not an error. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitCurrentBranchRemoteResult> currentBranchRemote(GitCurrentBranchRemoteParams params) {
        return caller.invoke("git.currentBranchRemote", params, GitCurrentBranchRemoteResult.class);
    }

    /**
     * Computes the unstaged diff of the entire Git working tree containing cwd, including untracked files. Uses the runtime's existing Git diff implementation without requiring a live model session. Repository-review SDK hosts and CLI frontends use this operation independently of the foreground session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<WorkspaceDiffResult> diff(GitDiffParams params) {
        return caller.invoke("git.diff", params, WorkspaceDiffResult.class);
    }

    /**
     * Collects the repository context of a working directory in one call: working tree root, repository identifier and host, current branch, and the HEAD and base commits. Every repository field is omitted when the path is not inside a git working tree, and the requested path is echoed back as `cwd`. The answer is the same `SessionWorkingDirectoryContext` that `session.metadata.recordContextChange` accepts, so a caller polling for a context change can forward the result unchanged. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on. It can become public once an SDK consumer needs to derive session context from a directory itself.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<MetadataGetWorkingDirectoryContextResult> workingDirectoryContext(GitWorkingDirectoryContextParams params) {
        return caller.invoke("git.workingDirectoryContext", params, MetadataGetWorkingDirectoryContextResult.class);
    }

    /**
     * Lists the GitHub repositories a working tree's remotes point at, one entry per distinct repository, so a caller can resolve a base and head repository without parsing remote URLs itself. When several remotes name the same repository, only the first is listed, and the entry keeps that remote name. Remotes pointing at no GitHub host are left out, so an empty list means the tree reaches GitHub through no remote. Failing to read the remotes is reported as an error rather than as an empty list, because the two mean different things to a caller. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitReposFromRemotesResult> reposFromRemotes(GitReposFromRemotesParams params) {
        return caller.invoke("git.reposFromRemotes", params, GitReposFromRemotesResult.class);
    }

}

/**
 * The answer to a repository predicate.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitBooleanResult(
    /** Whether the predicate holds. */
    @JsonProperty("value") Boolean value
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
        private Boolean value;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Boolean value) {
            this.value = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitBooleanResult build() {
            return new GitBooleanResult(WireJson.required(value, "value"));
        }
    }
}

/**
 * A branch in a local repository.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitBranchExistsParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Branch name to check. */
    @JsonProperty("branch") String branch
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
        private String gitRoot;
        private String branch;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitBranchExistsParams build() {
            return new GitBranchExistsParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(branch, "branch"));
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitBranchNameParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitBranchNameParams build() {
            return new GitBranchNameParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitChangeCountsParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitChangeCountsParams build() {
            return new GitChangeCountsParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * Counts of index, checkout, and untracked changes.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitChangeCountsResult(
    /** Number of index changes. */
    @JsonProperty("staged") Long staged,
    /** Number of tracked checkout changes. */
    @JsonProperty("unstaged") Long unstaged,
    /** Number of untracked entries. */
    @JsonProperty("untracked") Long untracked,
    /** Whether any status entries exist. */
    @JsonProperty("hasChanges") Boolean hasChanges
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
        private Long staged;
        private Long unstaged;
        private Long untracked;
        private Boolean hasChanges;

        /**
         * Sets the {@code staged} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staged(Long value) {
            this.staged = value;
            return this;
        }

        /**
         * Sets the {@code unstaged} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder unstaged(Long value) {
            this.unstaged = value;
            return this;
        }

        /**
         * Sets the {@code untracked} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder untracked(Long value) {
            this.untracked = value;
            return this;
        }

        /**
         * Sets the {@code hasChanges} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasChanges(Boolean value) {
            this.hasChanges = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitChangeCountsResult build() {
            return new GitChangeCountsResult(WireJson.required(staged, "staged"), WireJson.required(unstaged, "unstaged"), WireJson.required(untracked, "untracked"),
                    WireJson.required(hasChanges, "hasChanges"));
        }
    }
}

/**
 * Stage and commit all changes in a checkout.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitCommitAllParams(
    /** Absolute checkout directory. */
    @JsonProperty("cwd") String cwd,
    /** Commit message, passed as one Git argument. */
    @JsonProperty("message") String message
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
        private String cwd;
        private String message;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCommitAllParams build() {
            return new GitCommitAllParams(WireJson.required(cwd, "cwd"), WireJson.required(message, "message"));
        }
    }
}

/**
 * The created commit.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitCommitAllResult(
    /** Short commit hash. */
    @JsonProperty("commitHash") String commitHash,
    /** Commit message. */
    @JsonProperty("commitMessage") String commitMessage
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
        private String commitHash;
        private String commitMessage;

        /**
         * Sets the {@code commitHash} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder commitHash(String value) {
            this.commitHash = value;
            return this;
        }

        /**
         * Sets the {@code commitMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder commitMessage(String value) {
            this.commitMessage = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCommitAllResult build() {
            return new GitCommitAllResult(WireJson.required(commitHash, "commitHash"), WireJson.required(commitMessage, "commitMessage"));
        }
    }
}

/**
 * Create a branch at HEAD and push it with upstream tracking.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitCreateAndPushBranchParams.$NullableDeserializer.class)
record GitCreateAndPushBranchParams(
    /** Absolute checkout directory. */
    @JsonProperty("cwd") String cwd,
    /** New branch name. */
    @JsonProperty("branch") String branch,
    /** Remote name. Omission selects origin. */
    @JsonProperty("remote") String remote,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitCreateAndPushBranchParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private String branch;
        private String remote;
        private boolean $presence2;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remote(String value) {
            this.remote = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCreateAndPushBranchParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && remote == null) $explicitNulls.add("remote");
            return new GitCreateAndPushBranchParams(WireJson.required(cwd, "cwd"), WireJson.required(branch, "branch"), remote, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("remote") && remote == null) values.put("remote", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitCreateAndPushBranchParams> {
        @Override
        public GitCreateAndPushBranchParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitCreateAndPushBranchParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "remote");
            return new GitCreateAndPushBranchParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "branch", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "remote", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A worktree for an issue or pull request.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitCreateIssueWorktreeParams.$NullableDeserializer.class)
record GitCreateIssueWorktreeParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Issue or pull request number. */
    @JsonProperty("number") Long number,
    /** Resource title used in the branch name. */
    @JsonProperty("title") String title,
    /** Remote to fetch. Omission uses the normal remote. */
    @JsonProperty("remote") String remote,
    /** Worktree path template. */
    @JsonProperty("pathTemplate") String pathTemplate,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitCreateIssueWorktreeParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String gitRoot;
        private Long number;
        private String title;
        private String remote;
        private boolean $presence3;
        private String pathTemplate;
        private boolean $presence4;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code number} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder number(Long value) {
            this.number = value;
            return this;
        }

        /**
         * Sets the {@code title} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder title(String value) {
            this.title = value;
            return this;
        }

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remote(String value) {
            this.remote = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code pathTemplate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pathTemplate(String value) {
            this.pathTemplate = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCreateIssueWorktreeParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && remote == null) $explicitNulls.add("remote");
            if ($presence4 && pathTemplate == null) $explicitNulls.add("pathTemplate");
            return new GitCreateIssueWorktreeParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(number, "number"), WireJson.required(title, "title"), remote, pathTemplate,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("remote") && remote == null) values.put("remote", null);
        if ($explicitNulls.contains("pathTemplate") && pathTemplate == null) values.put("pathTemplate", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitCreateIssueWorktreeParams> {
        @Override
        public GitCreateIssueWorktreeParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitCreateIssueWorktreeParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "remote", "pathTemplate");
            return new GitCreateIssueWorktreeParams(WireJson.readProperty(context, tree, "gitRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "number", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "title", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "remote", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "pathTemplate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A worktree for an issue or pull request.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitCreatePullRequestWorktreeParams.$NullableDeserializer.class)
record GitCreatePullRequestWorktreeParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Issue or pull request number. */
    @JsonProperty("number") Long number,
    /** Resource title used in the branch name. */
    @JsonProperty("title") String title,
    /** Remote to fetch. Omission uses the normal remote. */
    @JsonProperty("remote") String remote,
    /** Worktree path template. */
    @JsonProperty("pathTemplate") String pathTemplate,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitCreatePullRequestWorktreeParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String gitRoot;
        private Long number;
        private String title;
        private String remote;
        private boolean $presence3;
        private String pathTemplate;
        private boolean $presence4;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code number} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder number(Long value) {
            this.number = value;
            return this;
        }

        /**
         * Sets the {@code title} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder title(String value) {
            this.title = value;
            return this;
        }

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remote(String value) {
            this.remote = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code pathTemplate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pathTemplate(String value) {
            this.pathTemplate = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCreatePullRequestWorktreeParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && remote == null) $explicitNulls.add("remote");
            if ($presence4 && pathTemplate == null) $explicitNulls.add("pathTemplate");
            return new GitCreatePullRequestWorktreeParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(number, "number"), WireJson.required(title, "title"), remote, pathTemplate,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("remote") && remote == null) values.put("remote", null);
        if ($explicitNulls.contains("pathTemplate") && pathTemplate == null) values.put("pathTemplate", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitCreatePullRequestWorktreeParams> {
        @Override
        public GitCreatePullRequestWorktreeParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitCreatePullRequestWorktreeParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "remote", "pathTemplate");
            return new GitCreatePullRequestWorktreeParams(WireJson.readProperty(context, tree, "gitRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "number", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "title", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "remote", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "pathTemplate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A worktree to create from a selected base.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitCreateWorktreeFromBaseParams.$NullableDeserializer.class)
record GitCreateWorktreeFromBaseParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Requested branch name. */
    @JsonProperty("branch") String branch,
    /** Permit a numeric suffix on branch collisions. */
    @JsonProperty("allowSuffix") Boolean allowSuffix,
    /** Base ref. Omission resolves the default branch, with a HEAD fallback. */
    @JsonProperty("baseRef") String baseRef,
    /** Worktree path template. Omission uses the normal sibling layout. */
    @JsonProperty("pathTemplate") String pathTemplate,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitCreateWorktreeFromBaseParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String gitRoot;
        private String branch;
        private Boolean allowSuffix;
        private String baseRef;
        private boolean $presence3;
        private String pathTemplate;
        private boolean $presence4;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code allowSuffix} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowSuffix(Boolean value) {
            this.allowSuffix = value;
            return this;
        }

        /**
         * Sets the {@code baseRef} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseRef(String value) {
            this.baseRef = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code pathTemplate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pathTemplate(String value) {
            this.pathTemplate = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCreateWorktreeFromBaseParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && baseRef == null) $explicitNulls.add("baseRef");
            if ($presence4 && pathTemplate == null) $explicitNulls.add("pathTemplate");
            return new GitCreateWorktreeFromBaseParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(branch, "branch"), WireJson.required(allowSuffix, "allowSuffix"), baseRef,
                    pathTemplate, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("baseRef") && baseRef == null) values.put("baseRef", null);
        if ($explicitNulls.contains("pathTemplate") && pathTemplate == null) values.put("pathTemplate", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitCreateWorktreeFromBaseParams> {
        @Override
        public GitCreateWorktreeFromBaseParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitCreateWorktreeFromBaseParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "baseRef", "pathTemplate");
            return new GitCreateWorktreeFromBaseParams(WireJson.readProperty(context, tree, "gitRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "branch", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "allowSuffix", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "baseRef", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "pathTemplate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A named worktree to create, reuse, or check for collisions.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitCreateWorktreeParams.$NullableDeserializer.class)
record GitCreateWorktreeParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Worktree branch name. */
    @JsonProperty("name") String name,
    /** Base ref. Omission resolves the default branch with a HEAD fallback. */
    @JsonProperty("baseRef") String baseRef,
    /** Worktree path template. */
    @JsonProperty("pathTemplate") String pathTemplate,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitCreateWorktreeParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String gitRoot;
        private String name;
        private String baseRef;
        private boolean $presence2;
        private String pathTemplate;
        private boolean $presence3;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code baseRef} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseRef(String value) {
            this.baseRef = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code pathTemplate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pathTemplate(String value) {
            this.pathTemplate = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCreateWorktreeParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && baseRef == null) $explicitNulls.add("baseRef");
            if ($presence3 && pathTemplate == null) $explicitNulls.add("pathTemplate");
            return new GitCreateWorktreeParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(name, "name"), baseRef, pathTemplate, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("baseRef") && baseRef == null) values.put("baseRef", null);
        if ($explicitNulls.contains("pathTemplate") && pathTemplate == null) values.put("pathTemplate", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitCreateWorktreeParams> {
        @Override
        public GitCreateWorktreeParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitCreateWorktreeParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "baseRef", "pathTemplate");
            return new GitCreateWorktreeParams(WireJson.readProperty(context, tree, "gitRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "baseRef", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "pathTemplate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A new worktree and the base ref actually used.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitCreatedWorktree(
    /** Worktree directory. */
    @JsonProperty("path") String path,
    /** Actual branch name, including any collision suffix. */
    @JsonProperty("branch") String branch,
    /** Actual base ref, including the HEAD fallback. */
    @JsonProperty("baseRef") String baseRef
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
        private String path;
        private String branch;
        private String baseRef;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code baseRef} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseRef(String value) {
            this.baseRef = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCreatedWorktree build() {
            return new GitCreatedWorktree(WireJson.required(path, "path"), WireJson.required(branch, "branch"), WireJson.required(baseRef, "baseRef"));
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitCurrentBranchParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCurrentBranchParams build() {
            return new GitCurrentBranchParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitCurrentBranchRemoteParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCurrentBranchRemoteParams build() {
            return new GitCurrentBranchRemoteParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * The remote the checked-out branch tracks.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitCurrentBranchRemoteResult(
    /** Name of the tracked remote. Reports `origin` whenever the working tree has no tracking configuration to read, including on a detached HEAD, so this is never null and never empty. */
    @JsonProperty("remote") String remote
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
        private String remote;

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remote(String value) {
            this.remote = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitCurrentBranchRemoteResult build() {
            return new GitCurrentBranchRemoteResult(WireJson.required(remote, "remote"));
        }
    }
}

/**
 * Repository and optional remote whose default branch to resolve.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitDefaultBranchParams.$NullableDeserializer.class)
record GitDefaultBranchParams(
    /** Absolute working-tree directory. */
    @JsonProperty("cwd") String cwd,
    /** Remote name. Omission selects the helper's normal remote. */
    @JsonProperty("remote") String remote,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitDefaultBranchParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private String remote;
        private boolean $presence1;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remote(String value) {
            this.remote = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitDefaultBranchParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && remote == null) $explicitNulls.add("remote");
            return new GitDefaultBranchParams(WireJson.required(cwd, "cwd"), remote, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("remote") && remote == null) values.put("remote", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitDefaultBranchParams> {
        @Override
        public GitDefaultBranchParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitDefaultBranchParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "remote");
            return new GitDefaultBranchParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "remote", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Directory or already-discovered root whose remotes to classify.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitDetectRemoteHostsParams.$NullableDeserializer.class)
record GitDetectRemoteHostsParams(
    /** Absolute directory, or the discovered root when fromRoot is true. */
    @JsonProperty("cwd") String cwd,
    /** Skip root discovery. Defaults to false. */
    @JsonProperty("fromRoot") Boolean fromRoot,
    /** Whether prior discovery found a root. False returns no known hosts. */
    @JsonProperty("found") Boolean found,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitDetectRemoteHostsParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private Boolean fromRoot;
        private boolean $presence1;
        private Boolean found;
        private boolean $presence2;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code fromRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fromRoot(Boolean value) {
            this.fromRoot = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code found} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder found(Boolean value) {
            this.found = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitDetectRemoteHostsParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && fromRoot == null) $explicitNulls.add("fromRoot");
            if ($presence2 && found == null) $explicitNulls.add("found");
            return new GitDetectRemoteHostsParams(WireJson.required(cwd, "cwd"), fromRoot, found, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("fromRoot") && fromRoot == null) values.put("fromRoot", null);
        if ($explicitNulls.contains("found") && found == null) values.put("found", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitDetectRemoteHostsParams> {
        @Override
        public GitDetectRemoteHostsParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitDetectRemoteHostsParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "fromRoot", "found");
            return new GitDetectRemoteHostsParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "fromRoot", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "found", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * The change made to a checkout file.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitDiffChangeType {
    /** The {@code added} variant. */
    ADDED("added"),
    /** The {@code modified} variant. */
    MODIFIED("modified"),
    /** The {@code deleted} variant. */
    DELETED("deleted"),
    /** The {@code renamed} variant. */
    RENAMED("renamed");

    private final String value;
    GitDiffChangeType(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitDiffChangeType fromValue(String value) {
        return WireJson.enumValue(values(), GitDiffChangeType::getValue, value, "GitDiffChangeType");
    }
}

/**
 * Working-tree changes to collect.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitDiffChangesParams.$NullableDeserializer.class)
record GitDiffChangesParams(
    /** Absolute working-tree directory. */
    @JsonProperty("cwd") String cwd,
    /** Omit whitespace-only changes. Defaults to false. */
    @JsonProperty("ignoreWhitespace") Boolean ignoreWhitespace,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitDiffChangesParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private Boolean ignoreWhitespace;
        private boolean $presence1;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code ignoreWhitespace} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ignoreWhitespace(Boolean value) {
            this.ignoreWhitespace = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitDiffChangesParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && ignoreWhitespace == null) $explicitNulls.add("ignoreWhitespace");
            return new GitDiffChangesParams(WireJson.required(cwd, "cwd"), ignoreWhitespace, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("ignoreWhitespace") && ignoreWhitespace == null) values.put("ignoreWhitespace", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitDiffChangesParams> {
        @Override
        public GitDiffChangesParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitDiffChangesParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "ignoreWhitespace");
            return new GitDiffChangesParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ignoreWhitespace", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Changed files in a checkout.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitDiffChangesResult(
    /** Changes in repository order. */
    @JsonProperty("changes") List<GitDiffFileChange> changes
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
        private List<GitDiffFileChange> changes;

        /**
         * Sets the {@code changes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder changes(List<GitDiffFileChange> value) {
            this.changes = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitDiffChangesResult build() {
            return new GitDiffChangesResult(WireJson.required(changes, "changes"));
        }
    }
}

/**
 * One changed file and its bounded diff.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitDiffFileChange(
    /** Repository-relative file path. */
    @JsonProperty("path") String path,
    /** Unified diff. */
    @JsonProperty("diff") String diff,
    /** Change kind: added, modified, deleted, or renamed. */
    @JsonProperty("changeType") GitDiffChangeType changeType,
    /** Previous path for a rename. */
    @JsonProperty("oldPath") String oldPath,
    /** Whether the diff exceeds its size budget. */
    @JsonProperty("isTruncated") Boolean isTruncated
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
        private String path;
        private String diff;
        private GitDiffChangeType changeType;
        private String oldPath;
        private Boolean isTruncated;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code diff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder diff(String value) {
            this.diff = value;
            return this;
        }

        /**
         * Sets the {@code changeType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder changeType(GitDiffChangeType value) {
            this.changeType = value;
            return this;
        }

        /**
         * Sets the {@code oldPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder oldPath(String value) {
            this.oldPath = value;
            return this;
        }

        /**
         * Sets the {@code isTruncated} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isTruncated(Boolean value) {
            this.isTruncated = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitDiffFileChange build() {
            return new GitDiffFileChange(WireJson.required(path, "path"), WireJson.required(diff, "diff"), WireJson.required(changeType, "changeType"), oldPath, isTruncated);
        }
    }
}

/**
 * Parameters for an unstaged repository diff without a live model session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitDiffParams(
    /** Absolute working directory. Changes cover its entire Git working tree. */
    @JsonProperty("cwd") String cwd,
    /** Ignore whitespace-only changes. Defaults to false. */
    @JsonProperty("ignoreWhitespace") Boolean ignoreWhitespace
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
        private String cwd;
        private Boolean ignoreWhitespace;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code ignoreWhitespace} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ignoreWhitespace(Boolean value) {
            this.ignoreWhitespace = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitDiffParams build() {
            return new GitDiffParams(WireJson.required(cwd, "cwd"), ignoreWhitespace);
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitFindRootCheckedParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitFindRootCheckedParams build() {
            return new GitFindRootCheckedParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * The directory and root-resolution policy for repository discovery.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitFindRootParams.$NullableDeserializer.class)
record GitFindRootParams(
    /** Absolute directory from which to discover the repository. */
    @JsonProperty("cwd") String cwd,
    /** Resolve a linked worktree to its main repository. Defaults to false. */
    @JsonProperty("resolveWorktrees") Boolean resolveWorktrees,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitFindRootParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private Boolean resolveWorktrees;
        private boolean $presence1;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code resolveWorktrees} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resolveWorktrees(Boolean value) {
            this.resolveWorktrees = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitFindRootParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && resolveWorktrees == null) $explicitNulls.add("resolveWorktrees");
            return new GitFindRootParams(WireJson.required(cwd, "cwd"), resolveWorktrees, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("resolveWorktrees") && resolveWorktrees == null) values.put("resolveWorktrees", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitFindRootParams> {
        @Override
        public GitFindRootParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitFindRootParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "resolveWorktrees");
            return new GitFindRootParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "resolveWorktrees", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Carry persisted trust from a repository root to a new worktree, without granting trust from a narrower subdirectory.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitInheritWorktreeTrustParams.$NullableDeserializer.class)
record GitInheritWorktreeTrustParams(
    /** Source checkout directory; resolved to the main repository root before the trust check. */
    @JsonProperty("source") String source,
    /** Destination worktree directory. */
    @JsonProperty("destination") String destination,
    /** Host configuration directory. Omission uses the normal configuration root. */
    @JsonProperty("configDir") String configDir,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitInheritWorktreeTrustParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String source;
        private String destination;
        private String configDir;
        private boolean $presence2;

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
         * Sets the {@code destination} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder destination(String value) {
            this.destination = value;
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
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitInheritWorktreeTrustParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && configDir == null) $explicitNulls.add("configDir");
            return new GitInheritWorktreeTrustParams(WireJson.required(source, "source"), WireJson.required(destination, "destination"), configDir, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("configDir") && configDir == null) values.put("configDir", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitInheritWorktreeTrustParams> {
        @Override
        public GitInheritWorktreeTrustParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitInheritWorktreeTrustParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "configDir");
            return new GitInheritWorktreeTrustParams(WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "destination", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "configDir", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A branch in a local repository.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitIsValidBranchNameParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Branch name to check. */
    @JsonProperty("branch") String branch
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
        private String gitRoot;
        private String branch;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitIsValidBranchNameParams build() {
            return new GitIsValidBranchNameParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(branch, "branch"));
        }
    }
}

/**
 * A worktree to receive checkout changes from the current HEAD.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitMoveWorktreeChangesParams.$NullableDeserializer.class)
record GitMoveWorktreeChangesParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Requested branch name. */
    @JsonProperty("branch") String branch,
    /** Permit a numeric suffix on branch collisions. */
    @JsonProperty("allowSuffix") Boolean allowSuffix,
    /** Worktree path template. Omission uses the normal sibling layout. */
    @JsonProperty("pathTemplate") String pathTemplate,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitMoveWorktreeChangesParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String gitRoot;
        private String branch;
        private Boolean allowSuffix;
        private String pathTemplate;
        private boolean $presence3;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code allowSuffix} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowSuffix(Boolean value) {
            this.allowSuffix = value;
            return this;
        }

        /**
         * Sets the {@code pathTemplate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pathTemplate(String value) {
            this.pathTemplate = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitMoveWorktreeChangesParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && pathTemplate == null) $explicitNulls.add("pathTemplate");
            return new GitMoveWorktreeChangesParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(branch, "branch"), WireJson.required(allowSuffix, "allowSuffix"), pathTemplate,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("pathTemplate") && pathTemplate == null) values.put("pathTemplate", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitMoveWorktreeChangesParams> {
        @Override
        public GitMoveWorktreeChangesParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitMoveWorktreeChangesParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "pathTemplate");
            return new GitMoveWorktreeChangesParams(WireJson.readProperty(context, tree, "gitRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "branch", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "allowSuffix", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "pathTemplate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A completed move or an actionable recovery message.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitMoveWorktreeResult.$NullableDeserializer.class)
record GitMoveWorktreeResult(
    /** Successful move, when present. */
    @JsonProperty("moved") GitMovedWorktree moved,
    /** Recovery instructions when the move failed. */
    @JsonProperty("failureMessage") String failureMessage,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitMoveWorktreeResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private GitMovedWorktree moved;
        private boolean $presence0;
        private String failureMessage;
        private boolean $presence1;

        /**
         * Sets the {@code moved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder moved(GitMovedWorktree value) {
            this.moved = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code failureMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder failureMessage(String value) {
            this.failureMessage = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitMoveWorktreeResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && moved == null) $explicitNulls.add("moved");
            if ($presence1 && failureMessage == null) $explicitNulls.add("failureMessage");
            return new GitMoveWorktreeResult(moved, failureMessage, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("moved") && moved == null) values.put("moved", null);
        if ($explicitNulls.contains("failureMessage") && failureMessage == null) values.put("failureMessage", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitMoveWorktreeResult> {
        @Override
        public GitMoveWorktreeResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitMoveWorktreeResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "moved", "failureMessage");
            return new GitMoveWorktreeResult(WireJson.readProperty(context, tree, "moved", new com.fasterxml.jackson.core.type.TypeReference<GitMovedWorktree>() {}), WireJson.readProperty(context, tree, "failureMessage", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A worktree with restored local changes.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitMovedWorktree(
    /** Destination directory. */
    @JsonProperty("path") String path,
    /** Actual branch name. */
    @JsonProperty("branch") String branch,
    /** Whether changes moved. */
    @JsonProperty("movedChanges") Boolean movedChanges,
    /** Submodules whose local changes remain in the source checkout. */
    @JsonProperty("leftBehindSubmodules") List<String> leftBehindSubmodules,
    /** Untracked nested repositories that remain in the source checkout. */
    @JsonProperty("leftBehindRepositories") List<String> leftBehindRepositories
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
        private String path;
        private String branch;
        private Boolean movedChanges;
        private List<String> leftBehindSubmodules;
        private List<String> leftBehindRepositories;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code movedChanges} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder movedChanges(Boolean value) {
            this.movedChanges = value;
            return this;
        }

        /**
         * Sets the {@code leftBehindSubmodules} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder leftBehindSubmodules(List<String> value) {
            this.leftBehindSubmodules = value;
            return this;
        }

        /**
         * Sets the {@code leftBehindRepositories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder leftBehindRepositories(List<String> value) {
            this.leftBehindRepositories = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitMovedWorktree build() {
            return new GitMovedWorktree(WireJson.required(path, "path"), WireJson.required(branch, "branch"), WireJson.required(movedChanges, "movedChanges"),
                    WireJson.required(leftBehindSubmodules, "leftBehindSubmodules"), WireJson.required(leftBehindRepositories, "leftBehindRepositories"));
        }
    }
}

/**
 * A Git value, or null when the requested identity does not exist.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitOptionalStringResult.$NullableDeserializer.class)
record GitOptionalStringResult(
    /** The resolved value. Null represents an absent root or branch identity. */
    @JsonProperty("value") String value,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitOptionalStringResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String value;
        private boolean $presence0;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(String value) {
            this.value = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitOptionalStringResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && value == null) $explicitNulls.add("value");
            return new GitOptionalStringResult(value, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitOptionalStringResult> {
        @Override
        public GitOptionalStringResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitOptionalStringResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "value");
            return new GitOptionalStringResult(WireJson.readProperty(context, tree, "value", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * A created or reused worktree.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitPreparedWorktree(
    /** Worktree directory. */
    @JsonProperty("path") String path,
    /** Actual branch name. */
    @JsonProperty("branch") String branch,
    /** Whether an existing worktree was reused. */
    @JsonProperty("reused") Boolean reused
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
        private String path;
        private String branch;
        private Boolean reused;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code reused} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reused(Boolean value) {
            this.reused = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitPreparedWorktree build() {
            return new GitPreparedWorktree(WireJson.required(path, "path"), WireJson.required(branch, "branch"), WireJson.required(reused, "reused"));
        }
    }
}

/**
 * Read a file from the HEAD tree, without changing the checkout.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitReadHeadFileParams(
    /** Absolute checkout directory. */
    @JsonProperty("cwd") String cwd,
    /** Repository-relative file path. */
    @JsonProperty("path") String path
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
        private String cwd;
        private String path;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitReadHeadFileParams build() {
            return new GitReadHeadFileParams(WireJson.required(cwd, "cwd"), WireJson.required(path, "path"));
        }
    }
}

/**
 * Known forge hosts reachable through repository remotes.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitRemoteHostDetection.$NullableDeserializer.class)
record GitRemoteHostDetection(
    /** Whether a remote points to Azure DevOps. */
    @JsonProperty("hasAzureDevOps") Boolean hasAzureDevOps,
    /** The Azure DevOps URL, when present. */
    @JsonProperty("azureDevOpsUrl") String azureDevOpsUrl,
    /** Whether a remote points to GitHub. */
    @JsonProperty("hasGitHub") Boolean hasGitHub,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitRemoteHostDetection { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean hasAzureDevOps;
        private String azureDevOpsUrl;
        private boolean $presence1;
        private Boolean hasGitHub;

        /**
         * Sets the {@code hasAzureDevOps} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasAzureDevOps(Boolean value) {
            this.hasAzureDevOps = value;
            return this;
        }

        /**
         * Sets the {@code azureDevOpsUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder azureDevOpsUrl(String value) {
            this.azureDevOpsUrl = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code hasGitHub} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasGitHub(Boolean value) {
            this.hasGitHub = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRemoteHostDetection build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && azureDevOpsUrl == null) $explicitNulls.add("azureDevOpsUrl");
            return new GitRemoteHostDetection(WireJson.required(hasAzureDevOps, "hasAzureDevOps"), azureDevOpsUrl, WireJson.required(hasGitHub, "hasGitHub"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("azureDevOpsUrl") && azureDevOpsUrl == null) values.put("azureDevOpsUrl", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitRemoteHostDetection> {
        @Override
        public GitRemoteHostDetection deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitRemoteHostDetection.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "azureDevOpsUrl");
            return new GitRemoteHostDetection(WireJson.readProperty(context, tree, "hasAzureDevOps", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "azureDevOpsUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "hasGitHub", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * A GitHub repository one of a working tree's remotes points at.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitRemoteRepository(
    /** Account or organization owning the repository. */
    @JsonProperty("owner") String owner,
    /** Repository name, without the owner. */
    @JsonProperty("name") String name,
    /** GitHub host serving the repository, which is not `github.com` for a GitHub Enterprise remote. */
    @JsonProperty("host") String host,
    /** Name of the first remote that produced this distinct repository entry, such as `origin` or `upstream`. */
    @JsonProperty("remoteName") String remoteName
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
        private String owner;
        private String name;
        private String host;
        private String remoteName;

        /**
         * Sets the {@code owner} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder owner(String value) {
            this.owner = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code remoteName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remoteName(String value) {
            this.remoteName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRemoteRepository build() {
            return new GitRemoteRepository(WireJson.required(owner, "owner"), WireJson.required(name, "name"), WireJson.required(host, "host"), WireJson.required(remoteName, "remoteName"));
        }
    }
}

/**
 * Repository and optional remote whose default branch to resolve.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitRemoteUrlParams.$NullableDeserializer.class)
record GitRemoteUrlParams(
    /** Absolute working-tree directory. */
    @JsonProperty("cwd") String cwd,
    /** Remote name. Omission selects the helper's normal remote. */
    @JsonProperty("remote") String remote,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitRemoteUrlParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private String remote;
        private boolean $presence1;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remote(String value) {
            this.remote = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRemoteUrlParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && remote == null) $explicitNulls.add("remote");
            return new GitRemoteUrlParams(WireJson.required(cwd, "cwd"), remote, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("remote") && remote == null) values.put("remote", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitRemoteUrlParams> {
        @Override
        public GitRemoteUrlParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitRemoteUrlParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "remote");
            return new GitRemoteUrlParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "remote", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitRemotesParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRemotesParams build() {
            return new GitRemotesParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * The remote names configured in a checkout.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitRemotesResult(
    /** Remote names in Git's order. */
    @JsonProperty("remotes") List<String> remotes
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
        private List<String> remotes;

        /**
         * Sets the {@code remotes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remotes(List<String> value) {
            this.remotes = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRemotesResult build() {
            return new GitRemotesResult(WireJson.required(remotes, "remotes"));
        }
    }
}

/**
 * Repository identity and forge host.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitRepoIdentifierInfo(
    /** Repository identifier. */
    @JsonProperty("identifier") String identifier,
    /** Forge type: github or ado. */
    @JsonProperty("hostType") SessionWorkingDirectoryContextHostType hostType,
    /** Forge host. */
    @JsonProperty("host") String host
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
        private String identifier;
        private SessionWorkingDirectoryContextHostType hostType;
        private String host;

        /**
         * Sets the {@code identifier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder identifier(String value) {
            this.identifier = value;
            return this;
        }

        /**
         * Sets the {@code hostType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostType(SessionWorkingDirectoryContextHostType value) {
            this.hostType = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRepoIdentifierInfo build() {
            return new GitRepoIdentifierInfo(WireJson.required(identifier, "identifier"), WireJson.required(hostType, "hostType"), WireJson.required(host, "host"));
        }
    }
}

/**
 * Repository identity, or null when no supported forge is configured.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitRepoIdentifierResult.$NullableDeserializer.class)
record GitRepoIdentifierResult(
    /** The detected repository. */
    @JsonProperty("repository") GitRepoIdentifierInfo repository,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitRepoIdentifierResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private GitRepoIdentifierInfo repository;
        private boolean $presence0;

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repository(GitRepoIdentifierInfo value) {
            this.repository = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRepoIdentifierResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && repository == null) $explicitNulls.add("repository");
            return new GitRepoIdentifierResult(repository, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("repository") && repository == null) values.put("repository", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitRepoIdentifierResult> {
        @Override
        public GitRepoIdentifierResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitRepoIdentifierResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "repository");
            return new GitRepoIdentifierResult(WireJson.readProperty(context, tree, "repository", new com.fasterxml.jackson.core.type.TypeReference<GitRepoIdentifierInfo>() {}), $explicitNulls);
        }
    }
}

/**
 * Git working tree whose GitHub remotes should be listed.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitReposFromRemotesParams(
    /** Absolute path to the root of the git working tree. */
    @JsonProperty("gitRoot") String gitRoot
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
        private String gitRoot;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitReposFromRemotesParams build() {
            return new GitReposFromRemotesParams(WireJson.required(gitRoot, "gitRoot"));
        }
    }
}

/**
 * The GitHub repositories a working tree's remotes point at.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitReposFromRemotesResult(
    /** One entry per distinct GitHub repository, in the order git reports the first remote for each repository. Empty when no remote points at a GitHub host, which a caller should read as `not connected to GitHub`. Failing to read the remotes is an error, not an empty list. */
    @JsonProperty("repositories") List<GitRemoteRepository> repositories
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
        private List<GitRemoteRepository> repositories;

        /**
         * Sets the {@code repositories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repositories(List<GitRemoteRepository> value) {
            this.repositories = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitReposFromRemotesResult build() {
            return new GitReposFromRemotesResult(WireJson.required(repositories, "repositories"));
        }
    }
}

/**
 * Working-tree path a git query applies to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitRepositoryIdentifierParams(
    /** Absolute path to a directory inside the git working tree to query. */
    @JsonProperty("cwd") String cwd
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
        private String cwd;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRepositoryIdentifierParams build() {
            return new GitRepositoryIdentifierParams(WireJson.required(cwd, "cwd"));
        }
    }
}

/**
 * Repository discovery, including the explicit not-found result.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitRootResult(
    /** Root path, or the resolver's empty path when no repository exists. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Whether the directory belongs to a repository. */
    @JsonProperty("found") Boolean found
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
        private String gitRoot;
        private Boolean found;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code found} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder found(Boolean value) {
            this.found = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitRootResult build() {
            return new GitRootResult(WireJson.required(gitRoot, "gitRoot"), WireJson.required(found, "found"));
        }
    }
}

/**
 * A textual result of a Git operation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitStringResult(
    /** The operation's text. */
    @JsonProperty("value") String value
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
        private String value;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(String value) {
            this.value = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitStringResult build() {
            return new GitStringResult(WireJson.required(value, "value"));
        }
    }
}

/**
 * A branch in a local repository.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitSwitchBranchParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Branch name to check. */
    @JsonProperty("branch") String branch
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
        private String gitRoot;
        private String branch;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitSwitchBranchParams build() {
            return new GitSwitchBranchParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(branch, "branch"));
        }
    }
}

/**
 * Directory context with optional expensive branch and base probes.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitWorkingDirectoryContextParams.$NullableDeserializer.class)
record GitWorkingDirectoryContextParams(
    /** Absolute working-tree directory. */
    @JsonProperty("cwd") String cwd,
    /** Include the default branch. Defaults to false. */
    @JsonProperty("includeDefaultBranch") Boolean includeDefaultBranch,
    /** Include merge-base probes. Defaults to true; false supports fast startup. */
    @JsonProperty("includeBaseCommit") Boolean includeBaseCommit,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitWorkingDirectoryContextParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private Boolean includeDefaultBranch;
        private boolean $presence1;
        private Boolean includeBaseCommit;
        private boolean $presence2;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code includeDefaultBranch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeDefaultBranch(Boolean value) {
            this.includeDefaultBranch = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code includeBaseCommit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeBaseCommit(Boolean value) {
            this.includeBaseCommit = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitWorkingDirectoryContextParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && includeDefaultBranch == null) $explicitNulls.add("includeDefaultBranch");
            if ($presence2 && includeBaseCommit == null) $explicitNulls.add("includeBaseCommit");
            return new GitWorkingDirectoryContextParams(WireJson.required(cwd, "cwd"), includeDefaultBranch, includeBaseCommit, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("includeDefaultBranch") && includeDefaultBranch == null) values.put("includeDefaultBranch", null);
        if ($explicitNulls.contains("includeBaseCommit") && includeBaseCommit == null) values.put("includeBaseCommit", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitWorkingDirectoryContextParams> {
        @Override
        public GitWorkingDirectoryContextParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitWorkingDirectoryContextParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "includeDefaultBranch", "includeBaseCommit");
            return new GitWorkingDirectoryContextParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "includeDefaultBranch", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "includeBaseCommit", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Tracked and untracked changes in a checkout.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitWorkingTreeStatus(
    /** Whether tracked files have unstaged changes. */
    @JsonProperty("hasUnstagedChanges") Boolean hasUnstagedChanges,
    /** Whether the index has staged changes. */
    @JsonProperty("hasStagedChanges") Boolean hasStagedChanges,
    /** Whether untracked files exist. */
    @JsonProperty("hasUntrackedFiles") Boolean hasUntrackedFiles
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
        private Boolean hasUnstagedChanges;
        private Boolean hasStagedChanges;
        private Boolean hasUntrackedFiles;

        /**
         * Sets the {@code hasUnstagedChanges} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasUnstagedChanges(Boolean value) {
            this.hasUnstagedChanges = value;
            return this;
        }

        /**
         * Sets the {@code hasStagedChanges} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasStagedChanges(Boolean value) {
            this.hasStagedChanges = value;
            return this;
        }

        /**
         * Sets the {@code hasUntrackedFiles} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasUntrackedFiles(Boolean value) {
            this.hasUntrackedFiles = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitWorkingTreeStatus build() {
            return new GitWorkingTreeStatus(WireJson.required(hasUnstagedChanges, "hasUnstagedChanges"), WireJson.required(hasStagedChanges, "hasStagedChanges"),
                    WireJson.required(hasUntrackedFiles, "hasUntrackedFiles"));
        }
    }
}

/**
 * Working-tree status and explicit failure policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitWorkingTreeStatusParams.$NullableDeserializer.class)
record GitWorkingTreeStatusParams(
    /** Absolute working-tree directory. */
    @JsonProperty("cwd") String cwd,
    /** Return a clean status on failure. Defaults to false, which propagates errors. */
    @JsonProperty("fallbackToClean") Boolean fallbackToClean,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitWorkingTreeStatusParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private Boolean fallbackToClean;
        private boolean $presence1;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code fallbackToClean} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fallbackToClean(Boolean value) {
            this.fallbackToClean = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitWorkingTreeStatusParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && fallbackToClean == null) $explicitNulls.add("fallbackToClean");
            return new GitWorkingTreeStatusParams(WireJson.required(cwd, "cwd"), fallbackToClean, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("fallbackToClean") && fallbackToClean == null) values.put("fallbackToClean", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitWorkingTreeStatusParams> {
        @Override
        public GitWorkingTreeStatusParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitWorkingTreeStatusParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "fallbackToClean");
            return new GitWorkingTreeStatusParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "fallbackToClean", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Checkout changes to summarize.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitWorktreeChangeSummaryParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Maximum number of files to include. */
    @JsonProperty("maxFiles") Long maxFiles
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
        private String gitRoot;
        private Long maxFiles;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code maxFiles} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder maxFiles(Long value) {
            this.maxFiles = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitWorktreeChangeSummaryParams build() {
            return new GitWorktreeChangeSummaryParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(maxFiles, "maxFiles"));
        }
    }
}

/**
 * A named worktree to create, reuse, or check for collisions.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitWorktreeNameAvailableParams.$NullableDeserializer.class)
record GitWorktreeNameAvailableParams(
    /** Absolute repository root. */
    @JsonProperty("gitRoot") String gitRoot,
    /** Worktree branch name. */
    @JsonProperty("name") String name,
    /** Base ref. Omission resolves the default branch with a HEAD fallback. */
    @JsonProperty("baseRef") String baseRef,
    /** Worktree path template. */
    @JsonProperty("pathTemplate") String pathTemplate,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitWorktreeNameAvailableParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String gitRoot;
        private String name;
        private String baseRef;
        private boolean $presence2;
        private String pathTemplate;
        private boolean $presence3;

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code baseRef} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseRef(String value) {
            this.baseRef = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code pathTemplate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pathTemplate(String value) {
            this.pathTemplate = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitWorktreeNameAvailableParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && baseRef == null) $explicitNulls.add("baseRef");
            if ($presence3 && pathTemplate == null) $explicitNulls.add("pathTemplate");
            return new GitWorktreeNameAvailableParams(WireJson.required(gitRoot, "gitRoot"), WireJson.required(name, "name"), baseRef, pathTemplate, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("baseRef") && baseRef == null) values.put("baseRef", null);
        if ($explicitNulls.contains("pathTemplate") && pathTemplate == null) values.put("pathTemplate", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitWorktreeNameAvailableParams> {
        @Override
        public GitWorktreeNameAvailableParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitWorktreeNameAvailableParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "baseRef", "pathTemplate");
            return new GitWorktreeNameAvailableParams(WireJson.readProperty(context, tree, "gitRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "baseRef", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "pathTemplate", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

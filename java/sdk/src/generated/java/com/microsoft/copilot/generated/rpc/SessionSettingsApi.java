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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code settings} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionSettingsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionSettingsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Returns a redacted snapshot of session runtime settings, with secrets and raw feature flags excluded. Internal: the runtime settings shape is a runtime-internal surface and is deliberately kept out of the public SDK, because consumers should not depend on the runtime's internal settings layout. It remains callable in-process and is expected to be reworked as the runtime internals are consolidated.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionSettingsSnapshot> snapshot() {
        return caller.invoke("session.settings.snapshot", java.util.Map.of("sessionId", this.sessionId), SessionSettingsSnapshot.class);
    }

    /**
     * Evaluates a named Rust-owned settings predicate without exposing raw feature flags. Internal: the raw feature-flag names and composition are runtime-internal, so this predicate-evaluation helper is kept out of the public SDK surface and is callable in-process only.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionSettingsEvaluatePredicateResult> evaluatePredicate(SessionSettingsEvaluatePredicateParams params) {
        return caller.invoke("session.settings.evaluatePredicate", RpcMapper.sessionParams(params, this.sessionId), SessionSettingsEvaluatePredicateResult.class);
    }

}

/**
 * Availability of built-in job tools surfaced to boundary consumers.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsBuiltInToolAvailabilitySnapshot(
    /** Whether the report-progress tool is available. */
    @JsonProperty("reportProgress") Boolean reportProgress,
    /** Whether the create-pull-request tool is available. */
    @JsonProperty("createPullRequest") Boolean createPullRequest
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
        private Boolean reportProgress;
        private Boolean createPullRequest;

        /**
         * Sets the {@code reportProgress} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reportProgress(Boolean value) {
            this.reportProgress = value;
            return this;
        }

        /**
         * Sets the {@code createPullRequest} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder createPullRequest(Boolean value) {
            this.createPullRequest = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsBuiltInToolAvailabilitySnapshot build() {
            return new SessionSettingsBuiltInToolAvailabilitySnapshot(reportProgress, createPullRequest);
        }
    }
}

/**
 * Named Rust-owned settings predicate to evaluate for this session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsEvaluatePredicateParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Predicate name. The runtime owns the raw feature-flag names and composition logic. */
    @JsonProperty("name") SessionSettingsPredicateName name,
    /** Tool name for tool-scoped predicates such as trivial-change handling. */
    @JsonProperty("toolName") String toolName
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private SessionSettingsPredicateName name;
        private String toolName;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder name(SessionSettingsPredicateName value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code toolName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder toolName(String value) {
            this.toolName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsEvaluatePredicateParams build() {
            return new SessionSettingsEvaluatePredicateParams(sessionId, WireJson.required(name, "name"), toolName);
        }
    }
}

/**
 * Result of evaluating a Rust-owned settings predicate.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsEvaluatePredicateResult(
    /** Whether the named settings predicate evaluated to enabled. */
    @JsonProperty("enabled") Boolean enabled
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
        private Boolean enabled;

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsEvaluatePredicateResult build() {
            return new SessionSettingsEvaluatePredicateResult(WireJson.required(enabled, "enabled"));
        }
    }
}

/**
 * Redacted job settings for a session. The job nonce is excluded.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsJobSnapshot(
    /** GitHub Actions event type for the job. */
    @JsonProperty("eventType") String eventType,
    /** Whether this is the workflow's trigger job. */
    @JsonProperty("isTriggerJob") Boolean isTriggerJob,
    /** Availability of job-specific built-in tools. */
    @JsonProperty("builtInToolAvailability") SessionSettingsBuiltInToolAvailabilitySnapshot builtInToolAvailability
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
        private String eventType;
        private Boolean isTriggerJob;
        private SessionSettingsBuiltInToolAvailabilitySnapshot builtInToolAvailability;

        /**
         * Sets the {@code eventType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder eventType(String value) {
            this.eventType = value;
            return this;
        }

        /**
         * Sets the {@code isTriggerJob} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isTriggerJob(Boolean value) {
            this.isTriggerJob = value;
            return this;
        }

        /**
         * Sets the {@code builtInToolAvailability} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder builtInToolAvailability(SessionSettingsBuiltInToolAvailabilitySnapshot value) {
            this.builtInToolAvailability = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsJobSnapshot build() {
            return new SessionSettingsJobSnapshot(eventType, isTriggerJob, builtInToolAvailability);
        }
    }
}

/**
 * Redacted model routing settings for a session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsModelSnapshot(
    /** Selected model identifier. */
    @JsonProperty("model") String model,
    /** Default reasoning effort for the selected model. */
    @JsonProperty("defaultReasoningEffort") String defaultReasoningEffort,
    /** Agent job identifier for the session. */
    @JsonProperty("instanceId") String instanceId,
    /** Agent service callback URL for job and progress updates. */
    @JsonProperty("callbackUrl") String callbackUrl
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
        private String model;
        private String defaultReasoningEffort;
        private String instanceId;
        private String callbackUrl;

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder model(String value) {
            this.model = value;
            return this;
        }

        /**
         * Sets the {@code defaultReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder defaultReasoningEffort(String value) {
            this.defaultReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code instanceId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder instanceId(String value) {
            this.instanceId = value;
            return this;
        }

        /**
         * Sets the {@code callbackUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder callbackUrl(String value) {
            this.callbackUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsModelSnapshot build() {
            return new SessionSettingsModelSnapshot(model, defaultReasoningEffort, instanceId, callbackUrl);
        }
    }
}

/**
 * Online-evaluation settings safe to expose across the SDK boundary.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsOnlineEvaluationSnapshot(
    /** Whether online evaluation is disabled. */
    @JsonProperty("disableOnlineEvaluation") Boolean disableOnlineEvaluation,
    /** Whether online-evaluation output-file generation is enabled. */
    @JsonProperty("enableOnlineEvaluationOutputFile") Boolean enableOnlineEvaluationOutputFile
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
        private Boolean disableOnlineEvaluation;
        private Boolean enableOnlineEvaluationOutputFile;

        /**
         * Sets the {@code disableOnlineEvaluation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder disableOnlineEvaluation(Boolean value) {
            this.disableOnlineEvaluation = value;
            return this;
        }

        /**
         * Sets the {@code enableOnlineEvaluationOutputFile} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableOnlineEvaluationOutputFile(Boolean value) {
            this.enableOnlineEvaluationOutputFile = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsOnlineEvaluationSnapshot build() {
            return new SessionSettingsOnlineEvaluationSnapshot(disableOnlineEvaluation, enableOnlineEvaluationOutputFile);
        }
    }
}

/**
 * Rust-owned settings predicates exposed across the SDK boundary. Raw feature-flag names are intentionally not part of the contract.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SessionSettingsPredicateName {
    /** The {@code githubIqEnabled} variant. */
    GITHUBIQENABLED("githubIqEnabled"),
    /** The {@code securityToolsEnabled} variant. */
    SECURITYTOOLSENABLED("securityToolsEnabled"),
    /** The {@code thirdPartySecurityPromptEnabled} variant. */
    THIRDPARTYSECURITYPROMPTENABLED("thirdPartySecurityPromptEnabled"),
    /** The {@code parallelValidationEnabled} variant. */
    PARALLELVALIDATIONENABLED("parallelValidationEnabled"),
    /** The {@code runtimeTimingTelemetryEnabled} variant. */
    RUNTIMETIMINGTELEMETRYENABLED("runtimeTimingTelemetryEnabled"),
    /** The {@code coAuthorHookEnabled} variant. */
    COAUTHORHOOKENABLED("coAuthorHookEnabled"),
    /** The {@code chronicleEnabled} variant. */
    CHRONICLEENABLED("chronicleEnabled"),
    /** The {@code contentExclusionSelfFetchEnabled} variant. */
    CONTENTEXCLUSIONSELFFETCHENABLED("contentExclusionSelfFetchEnabled"),
    /** The {@code capClaudeOpusTokenLimitsEnabled} variant. */
    CAPCLAUDEOPUSTOKENLIMITSENABLED("capClaudeOpusTokenLimitsEnabled"),
    /** The {@code codeReviewFeatureEnabled} variant. */
    CODEREVIEWFEATUREENABLED("codeReviewFeatureEnabled"),
    /** The {@code ccaUseTsAutofindEnabled} variant. */
    CCAUSETSAUTOFINDENABLED("ccaUseTsAutofindEnabled"),
    /** The {@code dependencyCheckerEnabled} variant. */
    DEPENDENCYCHECKERENABLED("dependencyCheckerEnabled"),
    /** The {@code dependabotCheckerEnabled} variant. */
    DEPENDABOTCHECKERENABLED("dependabotCheckerEnabled"),
    /** The {@code codeqlCheckerEnabled} variant. */
    CODEQLCHECKERENABLED("codeqlCheckerEnabled"),
    /** The {@code trivialChangeEnabled} variant. */
    TRIVIALCHANGEENABLED("trivialChangeEnabled"),
    /** The {@code trivialChangeSkipEnabled} variant. */
    TRIVIALCHANGESKIPENABLED("trivialChangeSkipEnabled"),
    /** The {@code trivialChangeEnabledForCodeReview} variant. */
    TRIVIALCHANGEENABLEDFORCODEREVIEW("trivialChangeEnabledForCodeReview"),
    /** The {@code trivialChangeSkipEnabledForCodeReview} variant. */
    TRIVIALCHANGESKIPENABLEDFORCODEREVIEW("trivialChangeSkipEnabledForCodeReview"),
    /** The {@code trivialChangeEnabledForTool} variant. */
    TRIVIALCHANGEENABLEDFORTOOL("trivialChangeEnabledForTool"),
    /** The {@code trivialChangeSkipEnabledForTool} variant. */
    TRIVIALCHANGESKIPENABLEDFORTOOL("trivialChangeSkipEnabledForTool");

    private final String value;
    SessionSettingsPredicateName(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SessionSettingsPredicateName fromValue(String value) {
        return WireJson.enumValue(values(), SessionSettingsPredicateName::getValue, value, "SessionSettingsPredicateName");
    }
}

/**
 * Redacted repository and GitHub host settings for a session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsRepoSnapshot(
    /** Repository name. */
    @JsonProperty("name") String name,
    /** GitHub repository database ID. */
    @JsonProperty("id") Double id,
    /** Checked-out repository branch. */
    @JsonProperty("branch") String branch,
    /** Checked-out commit SHA. */
    @JsonProperty("commit") String commit,
    /** Whether the repository is writable. */
    @JsonProperty("readWrite") Boolean readWrite,
    /** Repository owner login. */
    @JsonProperty("ownerName") String ownerName,
    /** GitHub repository owner database ID. */
    @JsonProperty("ownerId") Double ownerId,
    /** GitHub server base URL. */
    @JsonProperty("serverUrl") String serverUrl,
    /** GitHub server host name. */
    @JsonProperty("host") String host,
    /** Protocol used to access the GitHub host. */
    @JsonProperty("hostProtocol") String hostProtocol,
    /** GitHub secret-scanning service URL. */
    @JsonProperty("secretScanningUrl") String secretScanningUrl,
    /** Number of commits in the pull request. */
    @JsonProperty("prCommitCount") Double prCommitCount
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
        private String name;
        private Double id;
        private String branch;
        private String commit;
        private Boolean readWrite;
        private String ownerName;
        private Double ownerId;
        private String serverUrl;
        private String host;
        private String hostProtocol;
        private String secretScanningUrl;
        private Double prCommitCount;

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
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(Double value) {
            this.id = value;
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
         * Sets the {@code commit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder commit(String value) {
            this.commit = value;
            return this;
        }

        /**
         * Sets the {@code readWrite} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder readWrite(Boolean value) {
            this.readWrite = value;
            return this;
        }

        /**
         * Sets the {@code ownerName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerName(String value) {
            this.ownerName = value;
            return this;
        }

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(Double value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Sets the {@code serverUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverUrl(String value) {
            this.serverUrl = value;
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
         * Sets the {@code hostProtocol} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostProtocol(String value) {
            this.hostProtocol = value;
            return this;
        }

        /**
         * Sets the {@code secretScanningUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder secretScanningUrl(String value) {
            this.secretScanningUrl = value;
            return this;
        }

        /**
         * Sets the {@code prCommitCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder prCommitCount(Double value) {
            this.prCommitCount = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsRepoSnapshot build() {
            return new SessionSettingsRepoSnapshot(name, id, branch, commit, readWrite, ownerName, ownerId, serverUrl, host, hostProtocol, secretScanningUrl, prCommitCount);
        }
    }
}

/**
 * Redacted, serializable view of session runtime settings for SDK boundary consumers. Secrets and raw feature flags are intentionally excluded.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsSnapshot(
    /** Agent runtime version selector copied from the session settings, such as `latest` or a runtime release identifier. */
    @JsonProperty("version") String version,
    /** Name of the SDK client that created the session. */
    @JsonProperty("clientName") String clientName,
    /** Session timeout in milliseconds. */
    @JsonProperty("timeoutMs") Double timeoutMs,
    /** Session start time as Unix epoch milliseconds. */
    @JsonProperty("startTimeMs") Double startTimeMs,
    /** Redacted repository and host settings. */
    @JsonProperty("repo") SessionSettingsRepoSnapshot repo,
    /** Redacted model routing settings. */
    @JsonProperty("model") SessionSettingsModelSnapshot model,
    /** Redacted validation and memory-tool settings. */
    @JsonProperty("validation") SessionSettingsValidationSnapshot validation,
    /** Redacted job settings. */
    @JsonProperty("job") SessionSettingsJobSnapshot job,
    /** Online-evaluation settings safe for SDK consumers. */
    @JsonProperty("onlineEvaluation") SessionSettingsOnlineEvaluationSnapshot onlineEvaluation,
    /** Copilot API endpoint URL the session is pinned to, when one is set. Userinfo, query and fragment are removed because they can carry secrets. */
    @JsonProperty("copilotUrl") String copilotUrl,
    /** Whether the session's events log also records events from its subagents. */
    @JsonProperty("eventsLogIncludesSubagents") Boolean eventsLogIncludesSubagents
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
        private String version;
        private String clientName;
        private Double timeoutMs;
        private Double startTimeMs;
        private SessionSettingsRepoSnapshot repo;
        private SessionSettingsModelSnapshot model;
        private SessionSettingsValidationSnapshot validation;
        private SessionSettingsJobSnapshot job;
        private SessionSettingsOnlineEvaluationSnapshot onlineEvaluation;
        private String copilotUrl;
        private Boolean eventsLogIncludesSubagents;

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder version(String value) {
            this.version = value;
            return this;
        }

        /**
         * Sets the {@code clientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientName(String value) {
            this.clientName = value;
            return this;
        }

        /**
         * Sets the {@code timeoutMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder timeoutMs(Double value) {
            this.timeoutMs = value;
            return this;
        }

        /**
         * Sets the {@code startTimeMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder startTimeMs(Double value) {
            this.startTimeMs = value;
            return this;
        }

        /**
         * Sets the {@code repo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repo(SessionSettingsRepoSnapshot value) {
            this.repo = value;
            return this;
        }

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder model(SessionSettingsModelSnapshot value) {
            this.model = value;
            return this;
        }

        /**
         * Sets the {@code validation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder validation(SessionSettingsValidationSnapshot value) {
            this.validation = value;
            return this;
        }

        /**
         * Sets the {@code job} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder job(SessionSettingsJobSnapshot value) {
            this.job = value;
            return this;
        }

        /**
         * Sets the {@code onlineEvaluation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder onlineEvaluation(SessionSettingsOnlineEvaluationSnapshot value) {
            this.onlineEvaluation = value;
            return this;
        }

        /**
         * Sets the {@code copilotUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder copilotUrl(String value) {
            this.copilotUrl = value;
            return this;
        }

        /**
         * Sets the {@code eventsLogIncludesSubagents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder eventsLogIncludesSubagents(Boolean value) {
            this.eventsLogIncludesSubagents = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsSnapshot build() {
            return new SessionSettingsSnapshot(version, clientName, timeoutMs, startTimeMs, WireJson.required(repo, "repo"), WireJson.required(model, "model"),
                    WireJson.required(validation, "validation"), WireJson.required(job, "job"), WireJson.required(onlineEvaluation, "onlineEvaluation"), copilotUrl, eventsLogIncludesSubagents);
        }
    }
}

/**
 * Redacted validation and memory-tool settings for a session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSettingsValidationSnapshot(
    /** General validation timeout budget in seconds. */
    @JsonProperty("timeout") Double timeout,
    /** Dependabot validation timeout budget in seconds. */
    @JsonProperty("dependabotTimeout") Double dependabotTimeout,
    /** Whether CodeQL validation is enabled. */
    @JsonProperty("codeqlEnabled") Boolean codeqlEnabled,
    /** Whether code-review validation is enabled. */
    @JsonProperty("codeReviewEnabled") Boolean codeReviewEnabled,
    /** Model used for code-review validation. */
    @JsonProperty("codeReviewModel") String codeReviewModel,
    /** Whether advisory validation is enabled. */
    @JsonProperty("advisoryEnabled") Boolean advisoryEnabled,
    /** Whether secret-scanning validation is enabled. */
    @JsonProperty("secretScanningEnabled") Boolean secretScanningEnabled,
    /** Whether the memory-store tool is enabled. */
    @JsonProperty("memoryStoreEnabled") Boolean memoryStoreEnabled,
    /** Whether the memory-vote tool is enabled. */
    @JsonProperty("memoryVoteEnabled") Boolean memoryVoteEnabled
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
        private Double timeout;
        private Double dependabotTimeout;
        private Boolean codeqlEnabled;
        private Boolean codeReviewEnabled;
        private String codeReviewModel;
        private Boolean advisoryEnabled;
        private Boolean secretScanningEnabled;
        private Boolean memoryStoreEnabled;
        private Boolean memoryVoteEnabled;

        /**
         * Sets the {@code timeout} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder timeout(Double value) {
            this.timeout = value;
            return this;
        }

        /**
         * Sets the {@code dependabotTimeout} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dependabotTimeout(Double value) {
            this.dependabotTimeout = value;
            return this;
        }

        /**
         * Sets the {@code codeqlEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder codeqlEnabled(Boolean value) {
            this.codeqlEnabled = value;
            return this;
        }

        /**
         * Sets the {@code codeReviewEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder codeReviewEnabled(Boolean value) {
            this.codeReviewEnabled = value;
            return this;
        }

        /**
         * Sets the {@code codeReviewModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder codeReviewModel(String value) {
            this.codeReviewModel = value;
            return this;
        }

        /**
         * Sets the {@code advisoryEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder advisoryEnabled(Boolean value) {
            this.advisoryEnabled = value;
            return this;
        }

        /**
         * Sets the {@code secretScanningEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder secretScanningEnabled(Boolean value) {
            this.secretScanningEnabled = value;
            return this;
        }

        /**
         * Sets the {@code memoryStoreEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder memoryStoreEnabled(Boolean value) {
            this.memoryStoreEnabled = value;
            return this;
        }

        /**
         * Sets the {@code memoryVoteEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder memoryVoteEnabled(Boolean value) {
            this.memoryVoteEnabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSettingsValidationSnapshot build() {
            return new SessionSettingsValidationSnapshot(timeout, dependabotTimeout, codeqlEnabled, codeReviewEnabled, codeReviewModel, advisoryEnabled, secretScanningEnabled, memoryStoreEnabled,
                    memoryVoteEnabled);
        }
    }
}

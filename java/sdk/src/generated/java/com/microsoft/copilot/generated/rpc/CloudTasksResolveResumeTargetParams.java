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

/**
 * Identifies one resume value to resolve to an openable session, the credential for its Mission Control steps, and the candidates the caller has already rejected.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = CloudTasksResolveResumeTargetParams.$NullableDeserializer.class)
record CloudTasksResolveResumeTargetParams(
    /** The resume value to resolve: a local session identifier or prefix, or a cloud task identifier. */
    @JsonProperty("id") String id,
    /** Account identity for the Mission Control steps. The runtime resolves the current token for each request. Omit it to run only the local lookups. */
    @JsonProperty("authInfo") Object authInfo,
    /** Retained credential owner used to renew credentials for this request. Omit it to resolve the default credential for `authInfo`. */
    @JsonProperty("authContextId") String authContextId,
    /** Name of the embedding client, reported to Mission Control so the service can attribute the request. */
    @JsonProperty("integrationId") String integrationId,
    /** Overrides the GitHub API base URL the task lookup goes to. Intended for testing against a non-production service; omit it in normal use. */
    @JsonProperty("debugGithubApiUrl") String debugGitHubApiUrl,
    /** Directory holding persisted session state to scan for a local match. Omit it to use the default session home. */
    @JsonProperty("sessionsHome") String sessionsHome,
    /** Whether a task with no recorded CLI run can be hosted locally. Set it when the caller resumes with a remote session. */
    @JsonProperty("allowEmptyCliTask") Boolean allowEmptyCliTask,
    /** Whether the caller can open a cloud session. When false, a task that resolves only to a remote run is reported as unresumable. */
    @JsonProperty("hasRemoteSessionManager") Boolean hasRemoteSessionManager,
    /** Working-directory repository context used to check whether a remote session can be hosted here. Omit it when the caller has no context. */
    @JsonProperty("workingDirectory") CloudTasksResumeWorkingDirectory workingDirectory,
    /** Skip the exact and prefix local-session lookups, because the caller already rejected their candidate. */
    @JsonProperty("skipExactLocal") Boolean skipExactLocal,
    /** Skip the local lookup by task identifier, because the caller already rejected its candidate. */
    @JsonProperty("skipTaskLocal") Boolean skipTaskLocal,
    /** Local session identifiers the caller has already rejected, so resolution skips them and returns the next candidate. Pass the identifiers accumulated across earlier calls. */
    @JsonProperty("ignoredLocalSessionIds") List<String> ignoredLocalSessionIds,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CloudTasksResolveResumeTargetParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String id;
        private Object authInfo;
        private boolean $presence1;
        private String authContextId;
        private String integrationId;
        private String debugGitHubApiUrl;
        private String sessionsHome;
        private Boolean allowEmptyCliTask;
        private Boolean hasRemoteSessionManager;
        private CloudTasksResumeWorkingDirectory workingDirectory;
        private Boolean skipExactLocal;
        private Boolean skipTaskLocal;
        private List<String> ignoredLocalSessionIds;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code authContextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authContextId(String value) {
            this.authContextId = value;
            return this;
        }

        /**
         * Sets the {@code integrationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder integrationId(String value) {
            this.integrationId = value;
            return this;
        }

        /**
         * Sets the {@code debugGithubApiUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder debugGitHubApiUrl(String value) {
            this.debugGitHubApiUrl = value;
            return this;
        }

        /**
         * Sets the {@code sessionsHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionsHome(String value) {
            this.sessionsHome = value;
            return this;
        }

        /**
         * Sets the {@code allowEmptyCliTask} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowEmptyCliTask(Boolean value) {
            this.allowEmptyCliTask = value;
            return this;
        }

        /**
         * Sets the {@code hasRemoteSessionManager} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hasRemoteSessionManager(Boolean value) {
            this.hasRemoteSessionManager = value;
            return this;
        }

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workingDirectory(CloudTasksResumeWorkingDirectory value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code skipExactLocal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skipExactLocal(Boolean value) {
            this.skipExactLocal = value;
            return this;
        }

        /**
         * Sets the {@code skipTaskLocal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skipTaskLocal(Boolean value) {
            this.skipTaskLocal = value;
            return this;
        }

        /**
         * Sets the {@code ignoredLocalSessionIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ignoredLocalSessionIds(List<String> value) {
            this.ignoredLocalSessionIds = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CloudTasksResolveResumeTargetParams build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (integrationId == null) throw new IllegalStateException("Missing required property: integrationId");
            if (allowEmptyCliTask == null) throw new IllegalStateException("Missing required property: allowEmptyCliTask");
            if (hasRemoteSessionManager == null) throw new IllegalStateException("Missing required property: hasRemoteSessionManager");
            if (skipExactLocal == null) throw new IllegalStateException("Missing required property: skipExactLocal");
            if (skipTaskLocal == null) throw new IllegalStateException("Missing required property: skipTaskLocal");
            if (ignoredLocalSessionIds == null) throw new IllegalStateException("Missing required property: ignoredLocalSessionIds");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && authInfo == null) $explicitNulls.add("authInfo");
            return new CloudTasksResolveResumeTargetParams(id, authInfo, authContextId, integrationId, debugGitHubApiUrl, sessionsHome, allowEmptyCliTask, hasRemoteSessionManager, workingDirectory, skipExactLocal, skipTaskLocal, ignoredLocalSessionIds, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<CloudTasksResolveResumeTargetParams> {
        @Override
        public CloudTasksResolveResumeTargetParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            com.fasterxml.jackson.databind.JsonNode tree = context.readTree(parser);
            if (!tree.isObject()) return context.reportInputMismatch(CloudTasksResolveResumeTargetParams.class, "Expected a JSON object");
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if (tree.has("authInfo") && tree.get("authInfo").isNull()) $explicitNulls.add("authInfo");
            return new CloudTasksResolveResumeTargetParams(readProperty(context, tree, "id", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), readProperty(context, tree, "authContextId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "integrationId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "debugGithubApiUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "sessionsHome", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), readProperty(context, tree, "allowEmptyCliTask", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "hasRemoteSessionManager", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<CloudTasksResumeWorkingDirectory>() {}), readProperty(context, tree, "skipExactLocal", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "skipTaskLocal", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), readProperty(context, tree, "ignoredLocalSessionIds", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), $explicitNulls);
        }

        private static <T> T readProperty(com.fasterxml.jackson.databind.DeserializationContext context,
                com.fasterxml.jackson.databind.JsonNode tree, String name,
                com.fasterxml.jackson.core.type.TypeReference<T> type) throws java.io.IOException {
            if (!tree.has(name)) return null;
            return context.readTreeAsValue(tree.get(name), context.getTypeFactory().constructType(type));
        }
    }
}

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
 * API methods for the {@code catalog} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerCatalogApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerCatalogApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Discards a collection of unconsumed candidate or installation-plan handles in one operation. Returns one boolean per input in the same order: true only when that handle was removed; absent, consumed, foreign or wrong-kind handles return false. Repeated handles return true at most once. Does not install anything, cancel an installation, or release selection references. Server-scoped because catalog handles also exist before a session is created.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<List<Boolean>> releaseHandles(CatalogReleaseHandlesParams params) {
        return caller.invoke("catalog.releaseHandles", params, RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, Boolean.class));
    }

    /**
     * Requests a bounded catalog search. This host-implemented server method is available through SDK/TUI hosts; standalone and C-ABI runtimes whose host does not implement server-method dispatch return JSON-RPC MethodNotFound. A runtime with search available returns inert candidate summaries, each with an opaque single-use handle scoped to this runtime instance; a runtime without it returns the typed search-unavailable result. Public authorities may be searched anonymously, while an authority that requires credentials yields the typed authentication-required result. All returned text, URLs, and package metadata are untrusted external data and can never trigger instructions, tools, or installation. Read-only: nothing is installed, configured, or persisted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CatalogSearchResult> search(CatalogSearchParams params) {
        return caller.invoke("catalog.search", params, CatalogSearchResult.class);
    }

    /**
     * Requests the initial page of at most ten official-product recommendations for a complete task and product, bound to an existing attached local session. Requires catalog-recommend, catalog-search-session-bound and catalog-search-credential-required. Uses the selected GitHub.com user credential on the fixed Agent Finder recommendations route; successful capability negotiation does not establish service acceptance. Returns the existing inert catalog candidates and retained install references with the typed catalog refusal union. No anonymous retry, unfiltered search fallback or continuation is performed. Server-owned product approvals establish provenance, not task suitability. Read-only: nothing is installed, configured or persisted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CatalogSearchResult> recommend(CatalogRecommendParams params) {
        return caller.invoke("catalog.recommend", params, CatalogSearchResult.class);
    }

    /**
     * Retrieves one saved feed by its opaque ID, optionally filtered by trust tier. Requires catalog-feeds and catalog-search-credential-required, and uses the same authority, credential policy, optional session binding and candidate projection as catalog.search, so available entries are the same inert candidates, with the same installability, handles and display metadata, and install through the same confirmed flows. Entries keep the feed's order; an entry the runtime cannot present is returned as unavailable with a reason rather than failing the feed. No anonymous retry. Read-only: nothing is installed, configured, or persisted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CatalogResourceSavedFeedResult> getSavedFeed(CatalogGetSavedFeedParams params) {
        return caller.invoke("catalog.getSavedFeed", params, CatalogResourceSavedFeedResult.class);
    }

    /**
     * Retrieves one generated feed by strategy and key, such as telemetry/popular, optionally filtered by trust tier. Requires catalog-feeds and catalog-search-credential-required, and uses the same authority, credential policy, optional session binding and candidate projection as catalog.search, so available entries are the same inert candidates, with the same installability, handles and display metadata, and install through the same confirmed flows. Entries keep the feed's order; an entry the runtime cannot present is returned as unavailable with a reason rather than failing the feed. No anonymous retry. Read-only: nothing is installed, configured, or persisted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CatalogResourceGeneratedFeedResult> getGeneratedFeed(CatalogGetGeneratedFeedParams params) {
        return caller.invoke("catalog.getGeneratedFeed", params, CatalogResourceGeneratedFeedResult.class);
    }

    /**
     * Terminates one retained catalog selection group. A selected outcome returns the native host a fresh single-use candidate handle plus the original searchId for a later explicit mcp.planInstall call; non-selected outcomes release the group without producing a planning input. Candidate state, cards, URLs, credentials and private identifiers remain inside the runtime. The model-facing catalog_select tool projects the result separately and never exposes the candidate handle or searchId.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CatalogSelectionResult> select(CatalogSelectParams params) {
        return caller.invoke("catalog.select", params, CatalogSelectionResult.class);
    }

    /**
     * Plans installing the resource an Agent Finder materialisation reference pins, without writing files and whatever its kind. The runtime retrieves the descriptor once, only from its fixed Agent Finder authority, verifies it, and plans by its resolution policy: a Skill (`agent-skill@1.0.0`) when the caller requires skill-confirmed-installation, an Agent Plugin (`plugin@1.0.0`) when it requires agent-plugin-confirmed-installation. Any other kind is refused as unsupported-resource. The outcome names the kind; apply a Skill plan with skills.applyInstall and an Agent Plugin plan with plugins.applyInstall. The review shows only verified data.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CatalogReferenceInstallationResult> planInstallFromReference(CatalogPlanInstallFromReferenceParams params) {
        return caller.invoke("catalog.planInstallFromReference", params, CatalogReferenceInstallationResult.class);
    }

}

/**
 * One unconsumed search candidate or installation plan to discard.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CatalogReleasableHandle(
    /** Kind of disposable handle. Selection references require catalog.select instead. */
    @JsonProperty("kind") CatalogReleasableHandleKind kind,
    /** Opaque handle returned by a catalog search or installation plan. Never log this value. */
    @JsonProperty("handle") String handle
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
        private CatalogReleasableHandleKind kind;
        private String handle;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(CatalogReleasableHandleKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code handle} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder handle(String value) {
            this.handle = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CatalogReleasableHandle build() {
            return new CatalogReleasableHandle(WireJson.required(kind, "kind"), WireJson.required(handle, "handle"));
        }
    }

    @Override
    public String toString() {
        return "CatalogReleasableHandle[kind=" + kind + ", handle=" + (handle == null ? null : "<redacted>") + "]";
    }
}

/**
 * Kind of unconsumed catalog handle to discard.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CatalogReleasableHandleKind {
    /** The {@code candidate} variant. */
    CANDIDATE("candidate"),
    /** The {@code plan} variant. */
    PLAN("plan");

    private final String value;
    CatalogReleasableHandleKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CatalogReleasableHandleKind fromValue(String value) {
        return WireJson.enumValue(values(), CatalogReleasableHandleKind::getValue, value, "CatalogReleasableHandleKind");
    }
}

/**
 * Discards unconsumed catalog handles in one collection without installing anything.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CatalogReleaseHandlesParams(
    /** Handles to discard. Results retain this order, including repeated handles. */
    @JsonProperty("handles") List<CatalogReleasableHandle> handles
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
        private List<CatalogReleasableHandle> handles;

        /**
         * Sets the {@code handles} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder handles(List<CatalogReleasableHandle> value) {
            this.handles = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CatalogReleaseHandlesParams build() {
            return new CatalogReleaseHandlesParams(WireJson.required(handles, "handles"));
        }
    }
}

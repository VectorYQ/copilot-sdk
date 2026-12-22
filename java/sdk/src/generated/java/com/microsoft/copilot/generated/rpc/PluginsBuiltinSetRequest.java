/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.Objects;

/**
 * Trusted built-in plugin directories to use for this runtime process.
 * <p>
 * Required inputs are constructor arguments. Optional inputs have fluent setters.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
public final class PluginsBuiltinSetRequest {
    @com.fasterxml.jackson.annotation.JsonIgnore
    private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();

    /** Complete replacement set of trusted built-in plugin directories. Every entry must be an absolute local filesystem path no longer than 4096 characters. */
    @JsonProperty("paths")
    private final List<String> paths;

    /** When true, extensions from these plugins still request `extension-launch` permission from the host. By default the runtime approves verified built-in extension launches on the user's behalf. Must be set on the runtime's first built-in plugin registration; it is rejected once plugins were registered without it, as the client `builtinDirectories` option does. */
    @JsonProperty("requireLaunchApproval")
    private Boolean requireLaunchApproval;

    /**
     * Creates a request with its required inputs.
     *
     * @param paths Complete replacement set of trusted built-in plugin directories. Every entry must be an absolute local filesystem path no longer than 4096 characters.
     */
    public PluginsBuiltinSetRequest(List<String> paths) {
        this.paths = Objects.requireNonNull(paths, "paths");
    }

    /**
     * Returns the {@code paths} property.
     *
     * @return Complete replacement set of trusted built-in plugin directories. Every entry must be an absolute local filesystem path no longer than 4096 characters.
     */
    public List<String> getPaths() {
        return paths;
    }

    /**
     * Returns the {@code requireLaunchApproval} property.
     *
     * @return When true, extensions from these plugins still request `extension-launch` permission from the host. By default the runtime approves verified built-in extension launches on the user's behalf. Must be set on the runtime's first built-in plugin registration; it is rejected once plugins were registered without it, as the client `builtinDirectories` option does.
     */
    public Boolean getRequireLaunchApproval() {
        return requireLaunchApproval;
    }

    /**
     * Sets the {@code requireLaunchApproval} property.
     *
     * @param value When true, extensions from these plugins still request `extension-launch` permission from the host. By default the runtime approves verified built-in extension launches on the user's behalf. Must be set on the runtime's first built-in plugin registration; it is rejected once plugins were registered without it, as the client `builtinDirectories` option does.
     * @return this request
     */
    public PluginsBuiltinSetRequest setRequireLaunchApproval(Boolean value) {
        this.requireLaunchApproval = value;
        if (value == null) $explicitNulls.add("requireLaunchApproval");
        else $explicitNulls.remove("requireLaunchApproval");
        return this;
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("requireLaunchApproval") && requireLaunchApproval == null) values.put("requireLaunchApproval", null);
        return values;
    }
}

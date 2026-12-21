/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

package com.microsoft.copilot.rpc;

/** One explicit local directory root trusted by the session owner. */
public class TrustedRoot {
    private String path;
    private TrustedRootScope scope;

    /** Gets the absolute local directory path. @return the path */
    public String getPath() {
        return path;
    }

    /**
     * Sets the absolute local directory path.
     *
     * @param path
     *            the path
     * @return this trusted root
     */
    public TrustedRoot setPath(String path) {
        this.path = path;
        return this;
    }

    /** Gets the grant lifetime. @return the scope */
    public TrustedRootScope getScope() {
        return scope;
    }

    /**
     * Sets the grant lifetime.
     *
     * @param scope
     *            the scope
     * @return this trusted root
     */
    public TrustedRoot setScope(TrustedRootScope scope) {
        this.scope = scope;
        return this;
    }

    TrustedRoot cloneRoot() {
        return new TrustedRoot().setPath(path).setScope(scope);
    }
}

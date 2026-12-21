/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

import type { CopilotClient } from "../src/index.js";

export async function readCurrentAccount(client: CopilotClient) {
    const state = await client.rpc.account.getCurrentAuth();
    console.log(
        JSON.stringify({
            signedIn: state.authInfo !== undefined,
            hasCopilotUser: state.authInfo?.copilotUser !== undefined,
            authErrorCount: state.authErrors?.length ?? 0,
        })
    );
    return state;
}

export async function readSharedAccounts(client: CopilotClient) {
    const accounts = await client.rpc.account.list();
    console.log(`Available shared accounts: ${accounts.length}`);
    return accounts;
}

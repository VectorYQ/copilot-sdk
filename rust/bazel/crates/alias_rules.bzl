"""Alias that transitions its target to `compilation_mode=opt`.  Use `transition_alias="opt"` to enable."""

load("@rules_cc//cc:defs.bzl", "CcInfo")
load("@rules_rust//rust:rust_common.bzl", "COMMON_PROVIDERS")

def _transition_alias_impl(ctx):
    # `ctx.attr.actual` is a list of 1 item due to the transition
    providers = [ctx.attr.actual[0][provider] for provider in COMMON_PROVIDERS]
    if CcInfo in ctx.attr.actual[0]:
        providers.append(ctx.attr.actual[0][CcInfo])
    return providers

def _change_compilation_mode(compilation_mode):
    def _change_compilation_mode_impl(_settings, _attr):
        return {
            "//command_line_option:compilation_mode": compilation_mode,
        }

    return transition(
        implementation = _change_compilation_mode_impl,
        inputs = [],
        outputs = [
            "//command_line_option:compilation_mode",
        ],
    )

def _transition_alias_rule(compilation_mode):
    return rule(
        implementation = _transition_alias_impl,
        provides = COMMON_PROVIDERS,
        attrs = {
            "actual": attr.label(
                mandatory = True,
                doc = "`rust_library()` target to transition to `compilation_mode=opt`.",
                providers = COMMON_PROVIDERS,
                cfg = _change_compilation_mode(compilation_mode),
            ),
            "_allowlist_function_transition": attr.label(
                default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
            ),
        },
        doc = "Transitions a Rust library crate to the `compilation_mode=opt`.",
    )

transition_alias_dbg = _transition_alias_rule("dbg")
transition_alias_fastbuild = _transition_alias_rule("fastbuild")
transition_alias_opt = _transition_alias_rule("opt")

HUB_ALIASES = {
    "ahp": "@sdk_vendor__ahp-1.1.0//:ahp",
    "ahp-1.1.0": "@sdk_vendor__ahp-1.1.0//:ahp",
    "ahp-types": "@sdk_vendor__ahp-types-1.1.0//:ahp_types",
    "ahp-types-1.1.0": "@sdk_vendor__ahp-types-1.1.0//:ahp_types",
    "ahp-ws": "@sdk_vendor__ahp-ws-1.1.0//:ahp_ws",
    "ahp-ws-1.1.0": "@sdk_vendor__ahp-ws-1.1.0//:ahp_ws",
    "async-trait": "@sdk_vendor__async-trait-0.1.95//:async_trait",
    "async-trait-0.1.95": "@sdk_vendor__async-trait-0.1.95//:async_trait",
    "base64": "@sdk_vendor__base64-0.23.1//:base64",
    "base64-0.23.1": "@sdk_vendor__base64-0.23.1//:base64",
    "bytes": "@sdk_vendor__bytes-1.12.2//:bytes",
    "bytes-1.12.2": "@sdk_vendor__bytes-1.12.2//:bytes",
    "flate2": "@sdk_vendor__flate2-1.1.11//:flate2",
    "flate2-1.1.11": "@sdk_vendor__flate2-1.1.11//:flate2",
    "futures-util": "@sdk_vendor__futures-util-0.3.34//:futures_util",
    "futures-util-0.3.34": "@sdk_vendor__futures-util-0.3.34//:futures_util",
    "getrandom": "@sdk_vendor__getrandom-0.4.4//:getrandom",
    "getrandom-0.4.4": "@sdk_vendor__getrandom-0.4.4//:getrandom",
    "hpke": "@sdk_vendor__hpke-0.15.3//:hpke",
    "hpke-0.15.3": "@sdk_vendor__hpke-0.15.3//:hpke",
    "http": "@sdk_vendor__http-1.6.0//:http",
    "http-1.6.0": "@sdk_vendor__http-1.6.0//:http",
    "indexmap": "@sdk_vendor__indexmap-2.15.0//:indexmap",
    "indexmap-2.15.0": "@sdk_vendor__indexmap-2.15.0//:indexmap",
    "libc": "@sdk_vendor__libc-0.2.192//:libc",
    "libc-0.2.192": "@sdk_vendor__libc-0.2.192//:libc",
    "libloading": "@sdk_vendor__libloading-0.9.1//:libloading",
    "libloading-0.9.1": "@sdk_vendor__libloading-0.9.1//:libloading",
    "memchr": "@sdk_vendor__memchr-2.8.4//:memchr",
    "memchr-2.8.4": "@sdk_vendor__memchr-2.8.4//:memchr",
    "native-tls": "@sdk_vendor__native-tls-0.2.18//:native_tls",
    "native-tls-0.2.18": "@sdk_vendor__native-tls-0.2.18//:native_tls",
    "openssl": "@sdk_vendor__openssl-0.10.83//:openssl",
    "openssl-0.10.83": "@sdk_vendor__openssl-0.10.83//:openssl",
    "openssl-sys": "@sdk_vendor__openssl-sys-0.9.119//:openssl_sys",
    "openssl-sys-0.9.119": "@sdk_vendor__openssl-sys-0.9.119//:openssl_sys",
    "parking_lot": "@sdk_vendor__parking_lot-0.12.5//:parking_lot",
    "parking_lot-0.12.5": "@sdk_vendor__parking_lot-0.12.5//:parking_lot",
    "rand_chacha": "@sdk_vendor__rand_chacha-0.10.1//:rand_chacha",
    "rand_chacha-0.10.1": "@sdk_vendor__rand_chacha-0.10.1//:rand_chacha",
    "regex": "@sdk_vendor__regex-1.13.2//:regex",
    "regex-1.13.2": "@sdk_vendor__regex-1.13.2//:regex",
    "reqwest": "@sdk_vendor__reqwest-0.13.5//:reqwest",
    "reqwest-0.13.5": "@sdk_vendor__reqwest-0.13.5//:reqwest",
    "rusqlite": "@sdk_vendor__rusqlite-0.44.0//:rusqlite",
    "rusqlite-0.44.0": "@sdk_vendor__rusqlite-0.44.0//:rusqlite",
    "rustls": "@sdk_vendor__rustls-0.23.49//:rustls",
    "rustls-0.23.49": "@sdk_vendor__rustls-0.23.49//:rustls",
    "rustls-platform-verifier": "@sdk_vendor__rustls-platform-verifier-0.7.1//:rustls_platform_verifier",
    "rustls-platform-verifier-0.7.1": "@sdk_vendor__rustls-platform-verifier-0.7.1//:rustls_platform_verifier",
    "schemars": "@sdk_vendor__schemars-1.2.3//:schemars",
    "schemars-1.2.3": "@sdk_vendor__schemars-1.2.3//:schemars",
    "serde": "@sdk_vendor__serde-1.0.230//:serde",
    "serde-1.0.230": "@sdk_vendor__serde-1.0.230//:serde",
    "serde_json": "@sdk_vendor__serde_json-1.0.157//:serde_json",
    "serde_json-1.0.157": "@sdk_vendor__serde_json-1.0.157//:serde_json",
    "serial_test": "@sdk_vendor__serial_test-4.0.1//:serial_test",
    "serial_test-4.0.1": "@sdk_vendor__serial_test-4.0.1//:serial_test",
    "sha2": "@sdk_vendor__sha2-0.11.3//:sha2",
    "sha2-0.11.3": "@sdk_vendor__sha2-0.11.3//:sha2",
    "tar": "@sdk_vendor__tar-0.4.47//:tar",
    "tar-0.4.47": "@sdk_vendor__tar-0.4.47//:tar",
    "tempfile": "@sdk_vendor__tempfile-3.27.0//:tempfile",
    "tempfile-3.27.0": "@sdk_vendor__tempfile-3.27.0//:tempfile",
    "tokio": "@sdk_vendor__tokio-1.54.2//:tokio",
    "tokio-1.54.2": "@sdk_vendor__tokio-1.54.2//:tokio",
    "tokio-rustls": "@sdk_vendor__tokio-rustls-0.26.6//:tokio_rustls",
    "tokio-rustls-0.26.6": "@sdk_vendor__tokio-rustls-0.26.6//:tokio_rustls",
    "tokio-stream": "@sdk_vendor__tokio-stream-0.1.19//:tokio_stream",
    "tokio-stream-0.1.19": "@sdk_vendor__tokio-stream-0.1.19//:tokio_stream",
    "tokio-tungstenite": "@sdk_vendor__tokio-tungstenite-0.30.0//:tokio_tungstenite",
    "tokio-tungstenite-0.30.0": "@sdk_vendor__tokio-tungstenite-0.30.0//:tokio_tungstenite",
    "tokio-util": "@sdk_vendor__tokio-util-0.7.20//:tokio_util",
    "tokio-util-0.7.20": "@sdk_vendor__tokio-util-0.7.20//:tokio_util",
    "tracing": "@sdk_vendor__tracing-0.1.45//:tracing",
    "tracing-0.1.45": "@sdk_vendor__tracing-0.1.45//:tracing",
    "ureq": "@sdk_vendor__ureq-3.6.1//:ureq",
    "ureq-3.6.1": "@sdk_vendor__ureq-3.6.1//:ureq",
    "uuid": "@sdk_vendor__uuid-1.30.0//:uuid",
    "uuid-1.30.0": "@sdk_vendor__uuid-1.30.0//:uuid",
    "windows-sys": "@sdk_vendor__windows-sys-0.61.2//:windows_sys",
    "windows-sys-0.61.2": "@sdk_vendor__windows-sys-0.61.2//:windows_sys",
    "zip": "@sdk_vendor__zip-9.10.1//:zip",
    "zip-9.10.1": "@sdk_vendor__zip-9.10.1//:zip",
}

def hub_alias(name):
    """Expose a workspace dependency under its root or subpackage label."""
    native.alias(name = name, actual = HUB_ALIASES[name], tags = ["manual"])

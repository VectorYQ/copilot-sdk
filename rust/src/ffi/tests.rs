/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

#![cfg(test)]

use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use super::*;

static FFI_LIFECYCLE_TEST_LOCK: Mutex<()> = Mutex::new(());
static TEST_ALLOW_CLOSE: AtomicBool = AtomicBool::new(false);
static TEST_CLOSE_CALLS: AtomicUsize = AtomicUsize::new(0);
static TEST_SHUTDOWN_CALLS: AtomicUsize = AtomicUsize::new(0);

#[cfg(copilot_cli_host)]
pub(super) fn library_without_private_admission() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        #[cfg(unix)]
        let library = libloading::os::unix::Library::this().into();
        #[cfg(windows)]
        let library = libloading::os::windows::Library::this().unwrap().into();
        library
    })
}

#[test]
fn explicit_image_does_not_require_a_cli_entrypoint() {
    let directory = tempfile::tempdir().unwrap();
    let entrypoint = directory.path().join("no-cli");
    let image = directory.path().join("missing-runtime.node");
    let error = FfiHost::create(
        Some(&entrypoint),
        None,
        None,
        Vec::new(),
        Vec::new(),
        FfiHostTarget {
            configuration: None,
            server_id: Some(42),
            library_path: Some(&image),
            session_binding: None,
            file_logging_path: None,
        },
    )
    .err()
    .expect("the missing native image must fail");
    assert!(
        error
            .to_string()
            .contains("failed to resolve in-process runtime library"),
        "{error}"
    );
}

unsafe extern "C" fn test_host_shutdown(_server_id: u32) -> bool {
    TEST_SHUTDOWN_CALLS.fetch_add(1, Ordering::SeqCst);
    true
}

unsafe extern "C" fn test_connection_write(
    _connection_id: u32,
    _bytes: *const u8,
    _length: usize,
) -> bool {
    true
}

unsafe extern "C" fn test_connection_close(_connection_id: u32) -> bool {
    TEST_CLOSE_CALLS.fetch_add(1, Ordering::SeqCst);
    TEST_ALLOW_CLOSE.load(Ordering::SeqCst)
}

unsafe extern "C" fn test_set_ui_thread_handler(connection_id: u32, enabled: bool) -> bool {
    connection_id == 21 && enabled
}

unsafe extern "C" fn test_run_ui_action(connection_id: u32, action_id: u32) -> bool {
    connection_id == 21 && action_id == 42
}

#[test]
fn argv_adds_host_options_only_for_an_entrypoint() {
    let argv: Vec<String> = serde_json::from_slice(&build_argv_json(
        None,
        None,
        &["--log-level".into(), "debug".into()],
    ))
    .unwrap();
    assert_eq!(argv, ["--log-level", "debug"]);

    let argv: Vec<String> = serde_json::from_slice(&build_argv_json(
        Some(Path::new("index.js")),
        Some("microsoft/vscode"),
        &[],
    ))
    .unwrap();

    assert_eq!(
        argv,
        [
            "node",
            "index.js",
            "--embedded-host",
            "--no-auto-update",
            "--cli-login-sync-integration-id=microsoft/vscode",
        ]
    );
}

#[cfg(windows)]
#[test]
fn child_process_path_removes_windows_verbatim_prefix() {
    assert_eq!(
        path_for_child_process(PathBuf::from(r"\\?\D:\a\copilot-sdk\index.js")),
        PathBuf::from(r"D:\a\copilot-sdk\index.js")
    );
    assert_eq!(
        path_for_child_process(PathBuf::from(r"\\?\UNC\server\share\copilot-sdk\index.js")),
        PathBuf::from(r"\\server\share\copilot-sdk\index.js")
    );
}

#[test]
fn environment_overrides_inherited_variables_with_platform_key_casing() {
    let env: serde_json::Value = serde_json::from_slice(
        &build_env_json(&[
            ("COPILOT_HOME".into(), "original-home".into()),
            ("copilot_home".into(), "alias-home".into()),
            ("COPILOT_HOME".into(), "typed-home".into()),
            ("HTTP_PROXY".into(), "http://proxy".into()),
            ("http_proxy".into(), "http://proxy".into()),
        ])
        .unwrap(),
    )
    .unwrap();

    assert_eq!(env["COPILOT_HOME"], "typed-home");
    assert_eq!(env["HTTP_PROXY"], "http://proxy");
    if cfg!(windows) {
        assert!(env.get("copilot_home").is_none());
        assert!(env.get("http_proxy").is_none());
    } else {
        assert_eq!(env["copilot_home"], "alias-home");
        assert_eq!(env["http_proxy"], "http://proxy");
    }
    for (name, value) in std::env::vars_os() {
        let (Ok(name), Ok(value)) = (name.into_string(), value.into_string()) else {
            continue;
        };
        let name = if cfg!(windows) {
            name.to_uppercase()
        } else {
            name
        };
        if matches!(
            name.as_str(),
            "COPILOT_HOME" | "copilot_home" | "HTTP_PROXY" | "http_proxy"
        ) {
            continue;
        }
        assert!(
            env.get(&name) == Some(&serde_json::Value::String(value)),
            "startup environment must preserve inherited variable {name}"
        );
    }
}

#[cfg(any(unix, windows))]
#[test]
fn environment_preserves_non_unicode_explicit_settings() {
    const CHILD: &str = "COPILOT_FFI_ENVIRONMENT_TEST_KEY";
    if let Ok(key) = std::env::var(CHILD) {
        let environment: serde_json::Value = serde_json::from_slice(
            &build_env_json(&[("COPILOT_HOME".into(), "typed-home".into())]).unwrap(),
        )
        .unwrap();
        let normalized = if cfg!(windows) {
            key.to_uppercase()
        } else {
            key.clone()
        };
        assert_eq!(environment[&normalized], "\u{FFFD}");
        assert_eq!(environment["COPILOT_HOME"], "typed-home");
        assert!(environment.get("UNRELATED_NON_UNICODE").is_none());
        if !cfg!(windows) && key == "https_proxy" {
            assert_eq!(environment["HTTPS_PROXY"], "http://fallback.invalid:8080");
        }
        let overridden: serde_json::Value =
            serde_json::from_slice(&build_env_json(&[(key, "typed-setting".into())]).unwrap())
                .unwrap();
        assert_eq!(overridden[&normalized], "typed-setting");
        return;
    }

    #[cfg(unix)]
    let non_unicode = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xFF])
    };
    #[cfg(windows)]
    let non_unicode = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xD800])
    };
    let current = std::thread::current();
    for key in [
        "http_proxy",
        "HTTP_PROXY",
        "https_proxy",
        "HTTPS_PROXY",
        "COPILOT_PROXY_KERBEROS_SPN",
        "TMPDIR",
    ] {
        let output = std::process::Command::new(
            std::env::current_exe().expect("resolve current test executable"),
        )
        .args(["--exact", current.name().expect("test name"), "--nocapture"])
        .env_clear()
        .env(CHILD, key)
        .env("HTTPS_PROXY", "http://fallback.invalid:8080")
        .env("UNRELATED_NON_UNICODE", &non_unicode)
        .env(key, &non_unicode)
        .output()
        .expect("run isolated environment snapshot");
        assert!(
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "{key}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn callback_state_is_retained_until_connection_close_succeeds() {
    let _guard = FFI_LIFECYCLE_TEST_LOCK.lock().unwrap();
    TEST_ALLOW_CLOSE.store(false, Ordering::SeqCst);
    TEST_CLOSE_CALLS.store(0, Ordering::SeqCst);
    TEST_SHUTDOWN_CALLS.store(0, Ordering::SeqCst);

    let (tx, mut rx) = mpsc::unbounded_channel();
    let state_ptr = Box::into_raw(Box::new(CallbackState {
        tx: parking_lot::Mutex::new(Some(tx)),
        closing: AtomicBool::new(false),
    }));
    let shared = FfiShared {
        #[cfg(copilot_cli_host)]
        library: library_without_private_admission(),
        host_shutdown: test_host_shutdown,
        owns_host: true,
        connection_write: test_connection_write,
        connection_close: test_connection_close,
        connection_close_and_wait: None,
        connection_set_ui_thread_handler: test_set_ui_thread_handler,
        connection_run_ui_action: test_run_ui_action,
        server_id: AtomicU32::new(11),
        connection_id: AtomicU32::new(21),
        callback_state: AtomicPtr::new(state_ptr),
        closed: AtomicBool::new(false),
        operation_lock: parking_lot::Mutex::new(()),
        foreground_order: Arc::new(tokio::sync::Mutex::new(())),
        protocol_peers: parking_lot::Mutex::new(Some(Vec::new())),
        cleanup_done: tokio::sync::watch::channel(CleanupStatus::Pending).0,
        library_path: PathBuf::from("test-runtime"),
    };

    assert_eq!(shared.server_id(), Some(11));
    shared.close();
    assert_eq!(shared.server_id(), None);

    assert!(TEST_CLOSE_CALLS.load(Ordering::SeqCst) >= 1);
    assert_eq!(TEST_SHUTDOWN_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(shared.connection_id.load(Ordering::SeqCst), 0);
    assert!(shared.callback_state.load(Ordering::SeqCst).is_null());

    assert!(matches!(
        rx.try_recv(),
        Err(mpsc::error::TryRecvError::Empty)
    ));

    TEST_ALLOW_CLOSE.store(true, Ordering::SeqCst);
    while TEST_SHUTDOWN_CALLS.load(Ordering::SeqCst) == 0 {
        std::thread::sleep(Duration::from_millis(10));
    }

    assert!(TEST_CLOSE_CALLS.load(Ordering::SeqCst) >= 2);
    assert_eq!(TEST_SHUTDOWN_CALLS.load(Ordering::SeqCst), 1);
    assert!(matches!(
        rx.try_recv(),
        Err(mpsc::error::TryRecvError::Disconnected)
    ));

    let close_calls_after_cleanup = TEST_CLOSE_CALLS.load(Ordering::SeqCst);
    shared.close();
    assert_eq!(
        TEST_CLOSE_CALLS.load(Ordering::SeqCst),
        close_calls_after_cleanup
    );
    assert_eq!(TEST_SHUTDOWN_CALLS.load(Ordering::SeqCst), 1);
}

/// The runtime's end of stream points here: a zero-length run whose pointer is
/// not null.
static END_OF_STREAM: u8 = 0;

fn end_signal_reader() -> (*mut CallbackState, FfiReader) {
    let (tx, rx) = mpsc::unbounded_channel();
    let state_ptr = Box::into_raw(Box::new(CallbackState {
        tx: parking_lot::Mutex::new(Some(tx)),
        closing: AtomicBool::new(false),
    }));
    let reader = FfiReader {
        rx,
        leftover: Vec::new(),
        pos: 0,
    };
    (state_ptr, reader)
}

async fn read_to_end(reader: &mut FfiReader) -> Vec<u8> {
    use tokio::io::AsyncReadExt;
    let mut bytes = Vec::new();
    tokio::time::timeout(Duration::from_secs(5), reader.read_to_end(&mut bytes))
        .await
        .expect("the reader did not reach end of stream")
        .unwrap();
    bytes
}

#[tokio::test]
async fn a_zero_length_run_ends_the_reader_after_the_frames_before_it() {
    let (state_ptr, mut reader) = end_signal_reader();
    let frame = b"Content-Length: 2\r\n\r\n{}";
    on_outbound(state_ptr.cast(), frame.as_ptr(), frame.len());
    on_outbound(state_ptr.cast(), &raw const END_OF_STREAM, 0);

    assert_eq!(read_to_end(&mut reader).await, frame);
    assert_eq!(
        read_to_end(&mut reader).await,
        Vec::<u8>::new(),
        "a read after the end stays at end of stream",
    );
    drop(unsafe { Box::from_raw(state_ptr) });
}

/// Runtimes before the end of stream was reserved for every connection sent a
/// null pointer with length 0, and only for protocol connections.
#[tokio::test]
async fn a_null_zero_length_run_from_an_older_runtime_also_ends_the_reader() {
    let (state_ptr, mut reader) = end_signal_reader();
    on_outbound(state_ptr.cast(), std::ptr::null(), 0);

    assert_eq!(read_to_end(&mut reader).await, Vec::<u8>::new());
    drop(unsafe { Box::from_raw(state_ptr) });
}

#[test]
fn the_end_of_stream_while_the_host_closes_and_a_null_run_with_a_length_are_ignored() {
    for (closing, bytes, length) in [
        (true, &raw const END_OF_STREAM, 0),
        (false, std::ptr::null(), 1),
    ] {
        let (state_ptr, mut reader) = end_signal_reader();
        unsafe { &*state_ptr }
            .closing
            .store(closing, Ordering::SeqCst);
        on_outbound(state_ptr.cast(), bytes, length);

        assert!(matches!(
            reader.rx.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
        assert!(unsafe { &*state_ptr }.tx.lock().is_some());
        drop(unsafe { Box::from_raw(state_ptr) });
    }
}

/// A request already waiting on its response fails when the runtime ends the
/// stream, without the host having to write again to find out.
#[tokio::test]
async fn a_pending_request_fails_at_the_end_of_stream_without_another_write() {
    let (state_ptr, reader) = end_signal_reader();
    let (writer, mut written) = tokio::io::duplex(64 * 1024);
    let (notification_tx, _notifications) = mpsc::unbounded_channel();
    let (request_tx, _requests) = mpsc::unbounded_channel();
    let client = std::sync::Arc::new(crate::jsonrpc::JsonRpcClient::new(
        writer,
        reader,
        notification_tx,
        request_tx,
    ));
    let pending = tokio::spawn({
        let client = std::sync::Arc::clone(&client);
        async move { client.send_request("ping", None).await }
    });
    {
        use tokio::io::AsyncReadExt;
        let mut byte = [0_u8; 1];
        tokio::time::timeout(Duration::from_secs(5), written.read_exact(&mut byte))
            .await
            .expect("the request was not written")
            .unwrap();
    }

    on_outbound(state_ptr.cast(), &raw const END_OF_STREAM, 0);

    let result = tokio::time::timeout(Duration::from_secs(5), pending)
        .await
        .expect("the pending request did not resolve at end of stream")
        .unwrap();
    assert!(
        result.is_err(),
        "the pending request resolved without a response"
    );
    drop(unsafe { Box::from_raw(state_ptr) });
}

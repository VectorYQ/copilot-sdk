/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

package com.microsoft.copilot;

import static org.junit.jupiter.api.Assertions.*;
import static org.junit.platform.engine.discovery.DiscoverySelectors.selectClass;
import static org.mockito.Mockito.*;

import java.io.File;
import java.io.FileOutputStream;
import java.lang.management.ManagementFactory;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.AfterEachCallback;
import org.junit.jupiter.api.extension.ExtendWith;
import org.junit.jupiter.api.extension.ExtensionContext;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import org.mockito.MockedConstruction;
import org.opentest4j.TestAbortedException;

class ProxyDiagnosticsTest {
    @ParameterizedTest
    @ValueSource(booleans = {true, false})
    void stdoutEofReportsLauncherStateBeforeCleanup(boolean exited) throws Exception {
        var alive = new java.util.concurrent.atomic.AtomicBoolean(!exited);
        var launcher = mock(Process.class);
        var handle = mock(ProcessHandle.class);
        when(launcher.toHandle()).thenReturn(handle);
        when(launcher.isAlive()).thenAnswer(ignored -> alive.get());
        when(launcher.exitValue()).thenAnswer(ignored -> {
            if (alive.get()) {
                throw new IllegalThreadStateException("Launcher is still alive");
            }
            return exited ? -23 : 137;
        });
        when(launcher.descendants()).thenAnswer(ignored -> java.util.stream.Stream.empty());
        when(launcher.getInputStream()).thenReturn(java.io.InputStream.nullInputStream());
        when(launcher.getErrorStream()).thenReturn(java.io.InputStream.nullInputStream());
        when(handle.destroyForcibly()).thenAnswer(ignored -> {
            assertTrue(alive.get(), "Only a live launcher needs forced cleanup");
            alive.set(false);
            return true;
        });
        when(launcher.waitFor()).thenAnswer(ignored -> {
            assertFalse(alive.get(), "Launcher must exit before reaping");
            return exited ? -23 : 137;
        });
        try (var builders = mockConstruction(ProcessBuilder.class, (builder, context) -> {
            when(builder.start()).thenReturn(launcher);
            when(builder.environment()).thenReturn(new HashMap<>());
        }); var proxy = new CapiProxy()) {
            var failure = assertThrows(java.io.IOException.class, proxy::start);
            assertEquals(
                    "Failed to read proxy URL - server may have crashed ("
                            + (exited ? "launcher exited with code -23" : "launcher still alive") + ")",
                    failure.getMessage());
            assertFalse(proxy.isAlive());
            assertFalse(alive.get());
        }
        verify(handle, times(exited ? 0 : 1)).destroyForcibly();
        verify(launcher).waitFor();
        verify(launcher, never()).destroyForcibly();
    }

    @ParameterizedTest
    @ValueSource(booleans = {true, false})
    void exitedLauncherSparesUnrelatedProcesses(boolean exitsDuringSnapshot) throws Exception {
        // On Windows an exited launcher's descendants() also returns strangers whose
        // recorded parent once had the launcher's reused PID.
        var stranger = mock(ProcessHandle.class);
        when(stranger.isAlive()).thenReturn(true);
        when(stranger.parent()).thenReturn(java.util.Optional.empty());
        when(stranger.onExit()).thenReturn(java.util.concurrent.CompletableFuture.completedFuture(stranger));
        var alive = new java.util.concurrent.atomic.AtomicBoolean(exitsDuringSnapshot);
        var launcher = mock(Process.class);
        when(launcher.isAlive()).thenAnswer(ignored -> alive.get());
        when(launcher.descendants()).thenAnswer(ignored -> {
            alive.set(false);
            return java.util.stream.Stream.of(stranger);
        });
        when(launcher.getInputStream()).thenReturn(java.io.InputStream.nullInputStream());
        when(launcher.getErrorStream()).thenReturn(java.io.InputStream.nullInputStream());
        try (var builders = mockConstruction(ProcessBuilder.class, (builder, context) -> {
            when(builder.start()).thenReturn(launcher);
            when(builder.environment()).thenReturn(new HashMap<>());
        }); var proxy = new CapiProxy()) {
            assertThrows(java.io.IOException.class, proxy::start);
            assertFalse(proxy.isAlive());
        }
        verify(launcher).waitFor();
        verify(stranger, never()).destroyForcibly();
    }

    @Test
    void interruptedStopDrainsUnreadStderr(@TempDir Path directory) throws Exception {
        var diagnostic = "owned proxy diagnostic\n".getBytes(StandardCharsets.UTF_8);
        var stderr = new java.io.BufferedInputStream(new java.io.ByteArrayInputStream(diagnostic));
        var reaped = new java.util.concurrent.CountDownLatch(1);
        var alive = new java.util.concurrent.atomic.AtomicBoolean(true);
        var launcher = mock(Process.class);
        var handle = mock(ProcessHandle.class);
        when(launcher.toHandle()).thenReturn(handle);
        when(launcher.isAlive()).thenAnswer(ignored -> alive.get());
        when(launcher.descendants()).thenAnswer(ignored -> java.util.stream.Stream.empty());
        when(launcher.getInputStream()).thenReturn(
                new java.io.ByteArrayInputStream("Listening: http://127.0.0.1:1\n".getBytes(StandardCharsets.UTF_8)));
        when(launcher.getErrorStream()).thenAnswer(ignored -> {
            reaped.await();
            return stderr;
        });
        when(handle.destroyForcibly()).thenAnswer(ignored -> {
            alive.set(false);
            return true;
        });
        when(launcher.destroyForcibly()).thenAnswer(ignored -> {
            alive.set(false);
            // Unix Process.destroyForcibly closes the pipes before a late reader can drain.
            stderr.close();
            return launcher;
        });
        when(launcher.waitFor()).thenAnswer(ignored -> {
            assertFalse(alive.get(), "Launcher must be terminated before reaping");
            reaped.countDown();
            return 0;
        });
        var journal = directory.resolve("stderr.log");
        var capture = new ProxyDiagnostics.Capture(null, journal, new FileOutputStream(journal.toFile()));
        var diagnostics = mock(ProxyDiagnostics.class);
        when(diagnostics.open(any(CapiProxy.class))).thenReturn(capture);
        try (var builders = mockConstruction(ProcessBuilder.class, (builder, context) -> {
            when(builder.start()).thenReturn(launcher);
            when(builder.environment()).thenReturn(new HashMap<>());
        }); var proxy = new CapiProxy(diagnostics)) {
            try {
                proxy.start();
                Thread.currentThread().interrupt();
                var failure = assertThrows(InterruptedException.class, () -> proxy.stop(true));
                assertArrayEquals(diagnostic, Files.readAllBytes(journal));
                assertEquals(0, failure.getSuppressed().length);
                assertFalse(proxy.isAlive());
                assertFalse(Thread.currentThread().isInterrupted());
            } finally {
                reaped.countDown();
                Thread.interrupted();
            }
        }
    }

    @Test
    void startupFailureReapsDescendantsBeforeTheirParents() throws Exception {
        var child = mock(ProcessHandle.class);
        var parent = mock(ProcessHandle.class);
        var launcher = mock(Process.class);
        var launcherHandle = mock(ProcessHandle.class);
        var childAlive = new java.util.concurrent.atomic.AtomicBoolean(true);
        var parentAlive = new java.util.concurrent.atomic.AtomicBoolean(true);
        var launcherAlive = new java.util.concurrent.atomic.AtomicBoolean(true);
        when(child.parent()).thenReturn(java.util.Optional.of(parent));
        when(parent.parent()).thenReturn(java.util.Optional.empty());
        when(child.isAlive()).thenAnswer(ignored -> childAlive.get());
        when(parent.isAlive()).thenAnswer(ignored -> parentAlive.get());
        when(launcher.isAlive()).thenAnswer(ignored -> launcherAlive.get());
        when(launcher.toHandle()).thenReturn(launcherHandle);
        when(child.destroyForcibly()).thenAnswer(ignored -> {
            assertTrue(parentAlive.get(), "Parent exited before it could reap its child");
            childAlive.set(false);
            return true;
        });
        when(child.onExit()).thenAnswer(ignored -> {
            assertTrue(parentAlive.get(), "Child was orphaned before reaping");
            return java.util.concurrent.CompletableFuture.completedFuture(child);
        });
        when(parent.destroyForcibly()).thenAnswer(ignored -> {
            assertFalse(childAlive.get(), "Parent killed before child");
            assertTrue(launcherAlive.get(), "Launcher killed before parent");
            parentAlive.set(false);
            return true;
        });
        when(parent.onExit()).thenReturn(java.util.concurrent.CompletableFuture.completedFuture(parent));
        when(launcherHandle.destroyForcibly()).thenAnswer(ignored -> {
            assertFalse(parentAlive.get(), "Launcher killed before descendant retirement");
            launcherAlive.set(false);
            return true;
        });
        when(launcher.descendants()).thenAnswer(ignored -> java.util.stream.Stream.of(parent, child));
        when(launcher.getInputStream())
                .thenReturn(new java.io.ByteArrayInputStream("invalid startup\n".getBytes(StandardCharsets.UTF_8)));
        when(launcher.getErrorStream()).thenReturn(java.io.InputStream.nullInputStream());
        try (var builders = mockConstruction(ProcessBuilder.class, (builder, context) -> {
            when(builder.start()).thenReturn(launcher);
            when(builder.environment()).thenReturn(new HashMap<>());
        })) {
            var proxy = new CapiProxy();
            var failure = assertThrows(java.io.IOException.class, proxy::start);
            assertTrue(failure.getMessage().contains("Unexpected proxy output"), failure.getMessage());
            assertFalse(proxy.isAlive());
        }
        var order = inOrder(child, parent, launcherHandle, launcher);
        order.verify(child).destroyForcibly();
        order.verify(child).onExit();
        order.verify(parent).destroyForcibly();
        order.verify(parent).onExit();
        order.verify(launcherHandle).destroyForcibly();
        order.verify(launcher).waitFor();
    }

    @ParameterizedTest
    @ValueSource(strings = {"successful", "body", "setup", "teardown", "parent-teardown", "aborted", "startup",
            "interrupted", "unfinished", "crash", "journal", "unowned"})
    void ownedProxyOutputRespectsTheFinalVerdictAndProducerCompletion(String mode) throws Exception {
        var directory = Files.createTempDirectory(
                Files.createDirectories(Path.of(System.getProperty("project.build.directory", "target"),
                        "test-exception-logs", "proxy-regressions")),
                mode + "-");
        var output = directory.resolve("output.txt");
        var command = javaCommand();
        command.add(ProxyDiagnosticsTest.class.getName());
        command.add(mode);
        command.add(directory.toString());
        var process = new ProcessBuilder(command).redirectErrorStream(true).redirectOutput(output.toFile()).start();
        try {
            assertTrue(process.waitFor(60, TimeUnit.SECONDS), "Proxy capture regression hung: " + output);
        } finally {
            if (process.isAlive()) {
                var descendants = process.descendants().toList();
                descendants.forEach(ProcessHandle::destroyForcibly);
                process.destroyForcibly();
                process.waitFor();
                descendants.forEach(child -> child.onExit().join());
            }
        }
        var text = Files.readString(output);
        boolean success = mode.equals("successful") || mode.equals("interrupted") || mode.equals("unowned");
        assertEquals(success ? 0 : 1, process.exitValue(), text);
        assertEquals(!success || mode.equals("unowned"),
                text.contains(mode.equals("journal") ? "write failure canary" : "owned proxy diagnostic"), text);
        assertTrue(text.contains("foreign raw stderr"), text);
        if (mode.equals("unowned")) {
            assertFalse(Files.exists(directory.resolve("test-exception-logs/proxies")));
        } else
            try (var journals = Files.walk(directory.resolve("test-exception-logs/proxies"))) {
                var files = journals.filter(path -> path.toString().endsWith(".log")).toList();
                assertEquals(1, files.size(), files.toString());
                var journal = Files.readString(files.get(0));
                assertTrue(journal.contains(mode.equals("journal") ? "retained prefix" : "owned proxy diagnostic"),
                        journal);
                assertFalse(journal.contains("foreign raw stderr"), journal);
            }
        if (!mode.equals("journal")) {
            var identity = Files.readString(directory.resolve("proxy-pid.txt")).split("\n");
            var childPid = Long.parseLong(identity[0]);
            assertTrue(
                    ProcessHandle.of(childPid)
                            .filter(handle -> handle.info().startInstant()
                                    .map(start -> start.toString().equals(identity[1])).orElse(true))
                            .isEmpty(),
                    "Owned proxy was not reaped: " + childPid);
        }
        if (mode.equals("journal")) {
            assertTrue(text.contains("Proxy diagnostic journal failed"), text);
        }
        if (mode.equals("unfinished")) {
            assertTrue(text.contains("Owned proxy stderr was not joined"), text);
        }
    }

    private static ArrayList<String> javaCommand() {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        ManagementFactory.getRuntimeMXBean().getInputArguments().stream()
                .filter(value -> value.startsWith("-javaagent:") && value.contains("mockito")).forEach(command::add);
        command.add("-cp");
        command.add(System.getProperty("surefire.test.class.path", System.getProperty("java.class.path"))
                + File.pathSeparator + System.getProperty("jdk.module.path", ""));
        return command;
    }

    public static void main(String[] args) throws Exception {
        if (args[0].equals("proxy")) {
            runProxy(args[1]);
            return;
        }
        System.setProperty("proxy.probe.mode", args[0]);
        System.setProperty("project.build.directory", args[1]);
        System.err.println("foreign raw stderr");
        if (args[0].equals("journal")) {
            var directory = Files.createDirectories(Path.of(args[1], "test-exception-logs", "proxies"));
            var journal = directory.resolve("broken.log");
            var stream = new FileOutputStream(journal.toFile());
            var capture = new ProxyDiagnostics.Capture(null, journal, stream);
            var prefix = "retained prefix\n".getBytes(StandardCharsets.UTF_8);
            capture.write(prefix, prefix.length);
            assertEquals("retained prefix\n", Files.readString(journal));
            stream.close();
            var canary = "write failure canary\n".getBytes(StandardCharsets.UTF_8);
            capture.write(canary, canary.length);
            capture.complete();
            capture.checkJournal();
            return;
        }
        var summary = new org.junit.platform.launcher.listeners.SummaryGeneratingListener();
        try (var session = org.junit.platform.launcher.core.LauncherFactory.openSession()) {
            var request = org.junit.platform.launcher.core.LauncherDiscoveryRequestBuilder.request()
                    .selectors(selectClass(Probe.class))
                    .configurationParameter("junit.jupiter.execution.parallel.enabled", "false").build();
            session.getLauncher().execute(request, summary);
        }
        var result = summary.getSummary();
        result.printFailuresTo(new java.io.PrintWriter(System.err, true));
        assertEquals(1, result.getTestsSucceededCount(), "Proxy capture fixture must execute its test");
        assertEquals(0,
                result.getTestsFailedCount() + result.getTestsAbortedCount() + result.getTestsSkippedCount()
                        + result.getContainersFailedCount() + result.getContainersAbortedCount(),
                "Proxy capture fixture lifecycle must succeed");
    }

    private static void runProxy(String mode) throws Exception {
        System.err.println("owned proxy diagnostic");
        if (mode.equals("startup")) {
            System.out.println("invalid startup output");
            return;
        }
        try (var server = new ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))) {
            System.out.println("Listening: http://127.0.0.1:" + server.getLocalPort());
            System.out.flush();
            if (mode.equals("crash")) {
                System.exit(7);
            }
            try (var connection = server.accept()) {
                var input = connection.getInputStream();
                var header = new StringBuilder();
                int next;
                while (!header.toString().endsWith("\r\n\r\n") && (next = input.read()) != -1) {
                    header.append((char) next);
                }
                assertTrue(header.toString().startsWith("POST /stop"), header.toString());
                connection.getOutputStream().write("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .getBytes(StandardCharsets.US_ASCII));
                connection.getOutputStream().flush();
            }
        }
    }

    @ExtendWith(LateFailure.class)
    public static class Probe {
        private Process child;
        private CapiProxy proxy;
        private MockedConstruction<ProcessBuilder> builders;

        @BeforeEach
        void setup(ProxyDiagnostics diagnostics) throws Exception {
            var command = javaCommand();
            command.add(ProxyDiagnosticsTest.class.getName());
            command.add("proxy");
            command.add(mode());
            child = new ProcessBuilder(command).start();
            Files.writeString(Path.of(System.getProperty("project.build.directory"), "proxy-pid.txt"),
                    child.pid() + "\n" + child.info().startInstant().orElseThrow());
            builders = mockConstruction(ProcessBuilder.class, (builder, context) -> {
                when(builder.start()).thenReturn(child);
                when(builder.environment()).thenReturn(new HashMap<>());
            });
            proxy = mode().equals("unowned") ? new CapiProxy() : new CapiProxy(diagnostics);
            proxy.start();
            if (mode().equals("setup")) {
                fail("deliberate setup failure");
            }
        }

        @Test
        @CaptureProxyDiagnostics
        void ownsOnlyItsExplicitProxy() throws Exception {
            switch (mode()) {
                case "body" -> fail("deliberate body failure");
                case "aborted" -> throw new TestAbortedException("deliberate abort");
                case "interrupted" -> {
                    Thread.currentThread().interrupt();
                    assertThrows(InterruptedException.class, () -> proxy.stop(true));
                    assertFalse(proxy.isAlive());
                }
                default -> {
                }
            }
        }

        @AfterEach
        void cleanup() throws Exception {
            try {
                if (proxy != null && !mode().equals("unfinished")) {
                    proxy.stop(true);
                }
                if (mode().equals("teardown")) {
                    fail("deliberate teardown failure");
                }
            } finally {
                if (builders != null) {
                    builders.close();
                }
            }
        }
    }

    public static class LateFailure implements AfterEachCallback {
        @Override
        public void afterEach(ExtensionContext context) {
            if (mode().equals("parent-teardown")) {
                fail("deliberate later extension failure");
            }
        }
    }

    private static String mode() {
        return System.getProperty("proxy.probe.mode");
    }
}

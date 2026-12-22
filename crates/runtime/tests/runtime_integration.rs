// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Comprehensive end-to-end tests for `neo-runtime` public APIs.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use neo_runtime::{
    AtomicSeqGuard, CREATE_NO_WINDOW, EventBatch, EventPump, EventPumpConfig, HideConsoleWindowExt,
    KeyedSeqGuard, MAX_SANITIZED_FILENAME_BYTES, PushError, SeqGuard, Settled, TaskCancellation,
    TaskCancelled, TaskControlHandle, TaskState, TokioBridge, WINDOWS_RESERVED_NAMES,
    hide_console_window, hide_console_window_tokio, is_windows_reserved_name, lock_unpoisoned,
    rw_read_unpoisoned, rw_write_unpoisoned, sanitize_filename, settle, settle_anyhow,
    settle_result, settle_string, write_atomic, write_atomic_str,
};
use tokio::runtime::Builder;
use tokio::task::JoinHandle;

#[test]
fn tokio_bridge_construction_spawn_blocking_and_from_runtime() {
    let bridge = TokioBridge::new_multi_thread("", Some(0)).expect("build bridge");
    let async_res = bridge.block_on(async {
        let handle = bridge.spawn(async { 21 * 2 });
        settle(handle).await
    });
    assert_eq!(async_res, Settled::Completed(42));

    let blocking_res = bridge.block_on(async {
        let handle = bridge.spawn_blocking(|| "from-blocking".to_string());
        settle(handle).await
    });
    assert_eq!(
        blocking_res,
        Settled::Completed("from-blocking".to_string())
    );

    let rt = Arc::new(
        Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("build runtime"),
    );
    let wrapped = TokioBridge::from_runtime(Arc::clone(&rt));
    assert!(Arc::ptr_eq(wrapped.runtime(), &rt));
    let _enter = wrapped.enter();
    let owned_handle = wrapped.handle_owned();
    let val = wrapped.block_on(async move {
        settle(owned_handle.spawn(async { 7usize }))
            .await
            .into_option()
    });
    assert_eq!(val, Some(7));
}

#[test]
fn settle_helpers_handle_completed_cancelled_and_panicked_tasks() {
    let bridge = TokioBridge::new_default("runtime-settle-test").expect("build bridge");

    bridge.block_on(async {
        let sleeping = bridge.spawn(async {
            tokio::time::sleep(Duration::from_secs(60)).await;
            1u8
        });
        sleeping.abort();
        let settled = settle(sleeping).await;
        assert!(settled.is_cancelled());
        assert!(!settled.is_completed());
        assert!(!settled.is_panicked());
        assert!(settled.clone().into_string_result().is_err());
        assert!(settled.into_anyhow().is_err());

        let panicked: JoinHandle<u8> = bridge.spawn(async {
            std::panic::resume_unwind(Box::new("simulated worker failure"))
        });
        let settled_panic = settle(panicked).await;
        assert!(settled_panic.is_panicked());
        assert!(settled_panic.into_option().is_none());

        assert_eq!(
            settle_string(bridge.spawn(async { Ok::<_, String>(99u32) })).await,
            Ok(99)
        );
        assert_eq!(
            settle_anyhow(bridge.spawn(async { Ok::<_, anyhow::Error>(100u32) }))
                .await
                .expect("anyhow ok"),
            100
        );

        let aborted_custom = bridge.spawn(async {
            tokio::time::sleep(Duration::from_secs(60)).await;
            Ok::<u32, &'static str>(1)
        });
        aborted_custom.abort();
        assert_eq!(
            settle_result(aborted_custom, |_| "custom-cancelled").await,
            Err("custom-cancelled")
        );
    });
}

#[tokio::test]
async fn task_control_cancellation_cascades_and_pause_resume_cycles() {
    let parent = TaskCancellation::new();
    let child_a = parent.child();
    let child_b = parent.child();
    let grandchild = child_a.child();

    child_b.cancel();
    assert!(child_b.is_cancelled());
    assert!(!parent.is_cancelled());
    assert!(!child_a.is_cancelled());

    parent.cancel();
    assert!(parent.is_cancelled());
    assert!(child_a.is_cancelled());
    assert!(grandchild.is_cancelled());
    assert!(parent.child().is_cancelled());

    // Pause / resume cycle
    let handle = TaskControlHandle::new();
    assert_eq!(handle.state(), TaskState::Running);
    assert!(handle.check_cancelled_or_wait().await.is_ok());

    handle.pause();
    assert_eq!(handle.state(), TaskState::Paused);
    assert!(handle.is_paused());

    let h1 = handle.clone();
    let h2 = handle.clone();
    let w1 = tokio::spawn(async move { h1.check_cancelled_or_wait().await });
    let w2 = tokio::spawn(async move { h2.check_cancelled_or_wait().await });

    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!w1.is_finished() && !w2.is_finished());

    handle.resume();
    assert_eq!(handle.state(), TaskState::Running);
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), w1)
            .await
            .expect("w1 timeout")
            .expect("w1 join"),
        Ok(())
    );
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), w2)
            .await
            .expect("w2 timeout")
            .expect("w2 join"),
        Ok(())
    );
}

#[tokio::test]
async fn task_control_cancel_while_paused_and_parent_cascade() {
    let parent = TaskControlHandle::new();
    let child = parent.child_handle();
    child.pause();

    let c_clone = child.clone();
    let waiter = tokio::spawn(async move { c_clone.check_cancelled_or_wait().await });
    tokio::time::sleep(Duration::from_millis(20)).await;

    parent.cancel();
    assert_eq!(parent.state(), TaskState::Cancelled);
    assert_eq!(child.state(), TaskState::Cancelled);
    assert!(!child.is_paused());

    // Pausing an already-cancelled handle stays Cancelled.
    child.pause();
    assert_eq!(child.state(), TaskState::Cancelled);

    let outcome = tokio::time::timeout(Duration::from_secs(2), waiter)
        .await
        .expect("cancel timeout")
        .expect("join waiter");
    assert_eq!(outcome, Err(TaskCancelled));
    assert!(!child.wait_if_paused_or_cancelled().await);
}

#[tokio::test]
async fn event_pump_backpressure_batching_coalescing_and_close() {
    let (tx, mut pump) = EventPump::bounded(4, 2);

    for i in 1..=4 {
        assert!(tx.try_send(i).is_ok());
    }
    assert_eq!(tx.try_send(5), Err(PushError::Full(5)));
    assert_eq!(tx.total_dropped(), 1);

    let b1 = pump.recv_batch().await.expect("batch 1");
    assert_eq!(b1.events, vec![1, 2]);
    assert_eq!(b1.dropped_since_last, 1);
    assert!(b1.has_dropped());

    let b2 = pump.recv_batch().await.expect("batch 2");
    assert_eq!(b2.events, vec![3, 4]);
    assert_eq!(b2.dropped_since_last, 0);
    assert!(!b2.has_dropped());
    assert_eq!(pump.total_dropped(), 1);

    // Close leaves remaining buffered items drainable and rejects new sends as Closed.
    assert!(tx.try_send(99).is_ok());
    pump.close();
    assert!(tx.is_closed());
    assert_eq!(tx.try_send(100), Err(PushError::Closed(100)));
    let b3 = pump.recv_batch().await.expect("buffered after close");
    assert_eq!(b3.events, vec![99]);
    assert!(pump.recv_batch().await.is_none());

    // Coalescing latest per key while preserving unkeyed event ordering.
    #[derive(Debug, PartialEq, Eq)]
    enum Ev {
        Progress(&'static str, u32),
        Crash(&'static str),
    }

    let (ev_tx, mut ev_pump) = EventPump::channel(EventPumpConfig::new(16, 16));
    for ev in [
        Ev::Progress("dl-1", 10),
        Ev::Progress("dl-2", 20),
        Ev::Crash("boom-1"),
        Ev::Progress("dl-1", 55),
        Ev::Progress("dl-1", 100),
        Ev::Crash("boom-2"),
        Ev::Progress("dl-2", 80),
    ] {
        assert!(ev_tx.try_send(ev).is_ok());
    }

    let coalesced = ev_pump
        .recv_coalesced_batch(|ev| match ev {
            Ev::Progress(id, _) => Some(*id),
            Ev::Crash(_) => None,
        })
        .await
        .expect("coalesced batch");
    assert_eq!(
        coalesced.into_events(),
        vec![
            Ev::Crash("boom-1"),
            Ev::Progress("dl-1", 100),
            Ev::Crash("boom-2"),
            Ev::Progress("dl-2", 80),
        ]
    );

    // Async backpressure send waits until space is drained.
    let (bp_tx, mut bp_pump) = EventPump::bounded(2, 4);
    assert!(bp_tx.try_send("a").is_ok());
    assert!(bp_tx.try_send("b").is_ok());
    let sender_clone = bp_tx.clone();
    let waiting = tokio::spawn(async move { sender_clone.send("c").await });
    tokio::task::yield_now().await;
    assert!(!waiting.is_finished());
    assert_eq!(bp_pump.try_drain_batch().events, vec!["a", "b"]);
    assert!(waiting.await.expect("join waiting").is_ok());
    assert_eq!(bp_pump.try_drain_batch().events, vec!["c"]);
    assert_eq!(bp_pump.total_dropped(), 0);
}

#[test]
fn seq_guards_supersede_invalidate_and_prevent_keyed_aba() {
    let mut guard = SeqGuard::new();
    assert!(!guard.is_active());
    assert_eq!(guard.current(), None);

    let t1 = guard.next();
    let t2 = guard.next();
    assert!(t2 > t1);
    assert!(!guard.is_current(t1));
    assert!(guard.is_current(t2));
    guard.invalidate();
    assert!(!guard.is_active());
    assert!(!guard.is_current(t2));

    let atomic = AtomicSeqGuard::new();
    let a1 = atomic.next();
    let a2 = atomic.next();
    assert!(a2 > a1 && !atomic.is_current(a1) && atomic.is_current(a2));
    atomic.invalidate();
    assert!(!atomic.is_current(a2));
    assert_eq!(atomic.current(), None);
    let a3 = atomic.next();
    assert!(a3 > a2 && atomic.is_current(a3));

    let mut keyed: KeyedSeqGuard<String> = KeyedSeqGuard::new();
    let n1 = keyed.next("node-a".to_string());
    let m1 = keyed.next("node-b".to_string());
    assert!(keyed.is_current("node-a", n1));
    assert!(keyed.is_current("node-b", m1));
    assert!(!keyed.is_current("node-a", m1));

    assert!(keyed.invalidate("node-a"));
    assert!(!keyed.invalidate("node-a"));
    let n2 = keyed.next("node-a".to_string());
    assert_ne!(n1, n2);
    assert!(!keyed.is_current("node-a", n1));
    assert!(keyed.is_current("node-a", n2));

    keyed.retain(|k| k == "node-a");
    assert_eq!(keyed.len(), 1);
    assert!(!keyed.is_current("node-b", m1));

    keyed.invalidate_all();
    assert!(keyed.is_empty());
    assert!(!keyed.is_current("node-a", n2));
}

#[test]
fn sys_locks_write_atomic_console_flag_and_filename_sanitization() {
    // Poisoned Mutex & RwLock recovery.
    let mutex = Arc::new(Mutex::new(10u32));
    let m_clone = Arc::clone(&mutex);
    let _ = std::thread::spawn(move || {
        let mut g = m_clone.lock().expect("lock");
        *g = 42;
        std::panic::resume_unwind(Box::new("poison mutex"));
    })
    .join();
    assert!(mutex.is_poisoned());
    assert_eq!(*lock_unpoisoned(&mutex), 42);

    let rw = Arc::new(RwLock::new(String::from("init")));
    let rw_clone = Arc::clone(&rw);
    let _ = std::thread::spawn(move || {
        let mut g = rw_clone.write().expect("write");
        g.push_str("-poison");
        std::panic::resume_unwind(Box::new("poison rw"));
    })
    .join();
    assert!(rw.is_poisoned());
    assert_eq!(&*rw_read_unpoisoned(&rw), "init-poison");
    rw_write_unpoisoned(&rw).push_str("-ok");
    assert_eq!(&*rw_read_unpoisoned(&rw), "init-poison-ok");
    // write_atomic create, overwrite, invalid target, directory failure + temp cleanup.
    let dir = tempfile::tempdir().expect("tempdir");
    let nested = dir.path().join("sub").join("config.json");
    write_atomic(&nested, br#"{"v":1}"#).expect("create");
    assert_eq!(fs::read(&nested).expect("read v1"), br#"{"v":1}"#);
    write_atomic_str(&nested, r#"{"v":2}"#).expect("overwrite");
    assert_eq!(fs::read_to_string(&nested).expect("read v2"), r#"{"v":2}"#);
    assert_eq!(fs::read_dir(dir.path().join("sub")).expect("dir").count(), 1);
    assert!(write_atomic(Path::new(""), b"x").is_err());

    let dir_target = dir.path().join("existing-dir");
    fs::create_dir(&dir_target).expect("mkdir");
    assert!(write_atomic(&dir_target, b"fail").is_err());
    assert!(dir_target.is_dir());
    let leftovers: Vec<_> = fs::read_dir(dir.path())
        .expect("root dir")
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty());

    // CREATE_NO_WINDOW & command helpers.
    assert_eq!(CREATE_NO_WINDOW, 0x0800_0000);
    let mut std_cmd = std::process::Command::new("echo");
    hide_console_window(&mut std_cmd).hide_console_window();
    let mut tokio_cmd = tokio::process::Command::new("echo");
    hide_console_window_tokio(&mut tokio_cmd).hide_console_window();

    // All 22 canonical Windows reserved names + edge cases.
    assert_eq!(WINDOWS_RESERVED_NAMES.len(), 22);
    for reserved in WINDOWS_RESERVED_NAMES {
        assert!(is_windows_reserved_name(reserved));
        assert!(is_windows_reserved_name(&reserved.to_ascii_lowercase()));
        assert!(is_windows_reserved_name(&format!("{reserved}.txt")));
        assert!(is_windows_reserved_name(&format!("{reserved} .json")));
        let clean = sanitize_filename(reserved, "fallback");
        assert!(!is_windows_reserved_name(&clean));
        assert!(clean.starts_with('_'));
    }
    for extra in ["COM\u{00B2}", "lpt\u{00B3}.log", "AUX...", "NUL   "] {
        assert!(is_windows_reserved_name(extra));
        assert!(!is_windows_reserved_name(&sanitize_filename(extra, "fb")));
    }
    for ok in ["COM", "COM10", "console", "null", "1.21.4-beta", "我的文档 (2.1)"] {
        assert!(!is_windows_reserved_name(ok));
        assert_eq!(sanitize_filename(ok, "fb"), ok);
    }
    assert_eq!(sanitize_filename("我的:文档/测试...", "fb"), "我的_文档_测试");
    assert_eq!(sanitize_filename("a\\b/c*d?e\"f<g>h|i\x00j", "fb"), "a_b_c_d_e_f_g_h_i_j");
    assert_eq!(sanitize_filename("   ...   ", "默认文档"), "默认文档");
    assert_eq!(sanitize_filename("///", "fallback"), "fallback");
    assert_eq!(sanitize_filename("", "CON"), "_CON");
    assert_eq!(sanitize_filename("", "..."), "unnamed");

    let long_cjk = "超长文档标题名称测试".repeat(30);
    let bounded = sanitize_filename(&long_cjk, "fb");
    assert!(bounded.len() <= MAX_SANITIZED_FILENAME_BYTES && !bounded.is_empty());
}

#[test]
fn an_app_makes_a_batch_to_test_its_handler() {
    let batch = EventBatch::new(vec![("a", 1), ("b", 2), ("a", 3)]).with_dropped_since_last(2);
    assert!(batch.has_dropped());
    let batch = batch.coalesce_latest_by(|(key, _)| Some(*key));
    assert_eq!(batch.dropped_since_last, 2);
    assert_eq!(batch.into_events(), vec![("b", 2), ("a", 3)]);
    assert!(!EventBatch::new(vec![1]).has_dropped());
}

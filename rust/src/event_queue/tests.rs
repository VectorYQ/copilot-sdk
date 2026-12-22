// Copyright (c) Microsoft Corporation. All rights reserved.

#![cfg(test)]

use std::task::Context;

use futures_util::future::poll_fn;

use super::*;

fn event(id: &str, event_type: &str) -> Arc<SessionEvent> {
    Arc::new(SessionEvent {
        id: id.into(),
        timestamp: "2025-01-01T00:00:00Z".into(),
        parent_id: None,
        ephemeral: None,
        agent_id: None,
        debug_cli_received_at_ms: None,
        debug_ws_forwarded_at_ms: None,
        event_type: event_type.into(),
        data: serde_json::json!({}),
    })
}

async fn recv(receiver: &mut EventReceiver) -> Option<Arc<SessionEvent>> {
    poll_fn(|cx| receiver.poll_recv(cx)).await
}

// Reads the queue directly: `poll_recv` also spends Tokio's per-task budget and
// reports pending after about 128 ready receives in one poll.
fn try_recv(receiver: &mut EventReceiver) -> Option<Option<Arc<SessionEvent>>> {
    match receiver.try_recv() {
        Ok(event) => Some(Some(event)),
        Err(tokio::sync::mpsc::error::TryRecvError::Empty) => None,
        Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => Some(None),
    }
}

#[tokio::test]
async fn subscribers_keep_separate_ordered_queues_without_blocking_each_other() {
    let burst = 10_000;
    let (tx, mut stalled) = channel();
    let mut reader = tx.subscribe();
    for index in 0..burst {
        assert_eq!(
            tx.send(&event(&format!("e{index}"), "assistant.message_delta")),
            Ok(2)
        );
        assert_eq!(recv(&mut reader).await.unwrap().id, format!("e{index}"));
    }
    assert_eq!(tx.send(&event("done", "session.idle")), Ok(2));
    for index in 0..burst {
        assert_eq!(recv(&mut stalled).await.unwrap().id, format!("e{index}"));
    }
    for receiver in [&mut reader, &mut stalled] {
        let last = recv(receiver).await.unwrap();
        assert_eq!(
            (last.id.as_str(), last.event_type.as_str()),
            ("done", "session.idle")
        );
    }
}

#[tokio::test]
async fn a_late_subscriber_sees_only_events_sent_after_it_attached() {
    let (tx, mut early) = channel();
    tx.send(&event("before", "assistant.message")).unwrap();
    let mut late = tx.subscribe();
    tx.send(&event("after", "assistant.message")).unwrap();
    assert_eq!(recv(&mut early).await.unwrap().id, "before");
    assert_eq!(recv(&mut early).await.unwrap().id, "after");
    assert_eq!(recv(&mut late).await.unwrap().id, "after");
}

#[tokio::test]
async fn dropping_a_receiver_unsubscribes_it() {
    let (tx, rx) = channel();
    let kept = tx.subscribe();
    assert_eq!(tx.receiver_count(), 2);
    drop(rx);
    assert_eq!(tx.receiver_count(), 1);
    assert_eq!(tx.send(&event("a", "assistant.message")), Ok(1));
    drop(kept);
    assert_eq!(tx.send(&event("b", "assistant.message")), Err(NoReceivers));
    assert_eq!(tx.receiver_count(), 0);
}

#[tokio::test]
async fn queues_close_only_after_the_backlog_is_read_and_every_sender_is_gone() {
    let (tx, mut rx) = channel();
    let clone = tx.clone();
    let weak = tx.downgrade();
    assert!(weak.upgrade().is_some());
    tx.send(&event("a", "assistant.message")).unwrap();
    drop(tx);
    clone.send(&event("b", "assistant.message")).unwrap();
    assert_eq!(recv(&mut rx).await.unwrap().id, "a");
    assert_eq!(recv(&mut rx).await.unwrap().id, "b");
    // A sender is still alive, so the queue is open and merely empty.
    assert!(try_recv(&mut rx).is_none());
    drop(clone);
    assert!(weak.upgrade().is_none());
    assert!(recv(&mut rx).await.is_none());
}

#[test]
fn idle_subscribe_drop_cycles_release_closed_channels() {
    let tx = EventSender::new();
    for _ in 0..100 {
        let rx = tx.subscribe();
        assert_eq!(tx.shared.queues.lock().len(), 1);
        drop(rx);
    }
}

#[test]
fn sending_wakes_outside_the_registry_lock_and_shares_the_original_event() {
    use std::task::{Wake, Waker};

    struct SubscribeOnWake(EventSender);

    impl Wake for SubscribeOnWake {
        fn wake(self: Arc<Self>) {
            assert!(
                self.0.shared.queues.try_lock().is_some(),
                "send must release the registry lock before invoking a waker"
            );
            drop(self.0.subscribe());
        }
    }

    let (tx, mut rx) = channel();
    let waker = Waker::from(Arc::new(SubscribeOnWake(tx.clone())));
    assert!(rx.poll_recv(&mut Context::from_waker(&waker)).is_pending());
    let event = event("queued", "assistant.message");
    assert_eq!(tx.send(&event), Ok(1));
    assert!(Arc::ptr_eq(&try_recv(&mut rx).unwrap().unwrap(), &event));
}

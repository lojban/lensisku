use actix_web_lab::sse::{self, Sse};
use actix_web_lab::util::InfallibleStream;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use uuid::Uuid;

pub struct Broadcaster {
    inner: Mutex<BroadcasterInner>,
}

#[derive(Debug, Clone)]
struct ClientInfo {
    sse_sender: Option<mpsc::Sender<sse::Event>>,
    cancel_sender: mpsc::Sender<bool>,
    is_cancelled: bool,
}

#[derive(Debug, Clone)]
struct BroadcasterInner {
    // Map client_id to ClientInfo
    clients: HashMap<String, ClientInfo>,
}

impl Broadcaster {
    // ELI5: We're creating a special messenger (Arc) that many parts of our program can use
    // to send messages to each other. It's like a shared bulletin board that everyone can
    // post messages on and read from at the same time, without getting mixed up.
    pub fn create() -> Arc<Self> {
        // Initialize BroadcasterInner manually since it no longer derives Default
        let inner = BroadcasterInner {
            clients: HashMap::new(),
        };
        Arc::new(Broadcaster {
            inner: Mutex::new(inner),
        })
    }

    pub async fn cancel_import(&self, client_id: &str) -> Result<(), &'static str> {
        let mut inner = self.inner.lock();
        let client = inner.clients.get_mut(client_id).ok_or("not_found")?;
        if client.is_cancelled {
            return Err("already_cancelled");
        }
        client
            .cancel_sender
            .try_send(true)
            .map_err(|_| "not_active")?;
        client.is_cancelled = true;
        Ok(())
    }

    pub async fn list_active_imports(&self) -> Vec<String> {
        // Active imports are now just clients that haven't been cancelled
        self.inner
            .lock()
            .clients
            .iter()
            .filter(|(_, info)| !info.is_cancelled)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub async fn new_client(
        &self,
    ) -> (
        String,
        Sse<InfallibleStream<ReceiverStream<sse::Event>>>,
        mpsc::Receiver<bool>,
    ) {
        let (sse_tx, sse_rx) = mpsc::channel(32);
        let (cancel_tx, cancel_rx) = mpsc::channel(1); // Channel for cancellation signal
        let client_id = Uuid::new_v4().to_string();

        let client_info = ClientInfo {
            sse_sender: Some(sse_tx),
            cancel_sender: cancel_tx,
            is_cancelled: false,
        };

        self.inner
            .lock()
            .clients
            .insert(client_id.clone(), client_info);

        (
            client_id,
            Sse::from_infallible_receiver(sse_rx),
            cancel_rx, // Return the receiver for the service to listen on
        )
    }

    pub async fn broadcast(&self, client_id: &str, msg: &str) -> Result<(), &'static str> {
        let sender = self
            .inner
            .lock()
            .clients
            .get(client_id)
            .and_then(|client| client.sse_sender.clone())
            .ok_or("stream_closed")?;

        // A detached import can still be cancelled. Stop queueing progress for a
        // disconnected reader, without blocking unrelated jobs or losing its ID.
        let send = sender.send(sse::Data::new(msg).into());
        if matches!(
            tokio::time::timeout(std::time::Duration::from_secs(15), send).await,
            Ok(Ok(()))
        ) {
            return Ok(());
        }
        if let Some(client) = self.inner.lock().clients.get_mut(client_id) {
            client.sse_sender = None;
        }
        Err("stream_closed")
    }

    pub async fn remove_client(&self, client_id: &str) {
        self.inner.lock().clients.remove(client_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn disconnected_stream_leaves_cancellation_available() {
        let jobs = Broadcaster::create();
        let (id, stream, mut rx) = jobs.new_client().await;
        drop(stream);
        assert!(jobs.broadcast(&id, "{}").await.is_err());
        assert!(jobs.cancel_import(&id).await.is_ok());
        assert_eq!(rx.try_recv(), Ok(true));
    }

    #[tokio::test]
    async fn cancellation_is_delivered_once_and_only_to_the_requested_job() {
        let jobs = Broadcaster::create();
        let (first, _stream, mut rx) = jobs.new_client().await;
        let (second, _stream2, mut rx2) = jobs.new_client().await;
        assert!(jobs.cancel_import(&first).await.is_ok());
        assert_eq!(rx.try_recv(), Ok(true));
        assert!(jobs.cancel_import(&first).await.is_err());
        assert!(rx.try_recv().is_err());
        assert!(rx2.try_recv().is_err());
        assert_eq!(jobs.list_active_imports().await, vec![second.clone()]);
        jobs.remove_client(&second).await;
        assert!(jobs.cancel_import(&second).await.is_err());
    }

    #[tokio::test]
    async fn waiting_for_a_slow_reader_does_not_lock_the_registry() {
        let jobs = Broadcaster::create();
        let (id, _stream, _) = jobs.new_client().await;
        for _ in 0..32 {
            jobs.broadcast(&id, "{}").await.unwrap();
        }
        let pending = jobs.broadcast(&id, "{}");
        tokio::pin!(pending);
        tokio::select! {
            biased;
            _ = &mut pending => panic!("a full stream should wait for capacity"),
            _ = tokio::task::yield_now() => {}
        }
        assert!(jobs.inner.try_lock().is_some());
    }
}

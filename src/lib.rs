pub mod router;
pub mod types;
pub mod message_service;
#[cfg(test)]
mod tests {
    use tokio::task;
    use crate::message_service::MessageService;
    use crate::router::TxRouter;
    use crate::types::{Message, Transaction};

    #[tokio::test]
    async fn test_submit_and_count() {
        let router = TxRouter::new();

        router.submit(Transaction {
            id: 1,
            wallet: "alice".into(),
            value: 100,
        }).await;

        assert_eq!(router.pending_count().await, 1);
    }

    #[tokio::test]
    async fn test_batch_creation() {
        let message_service = MessageService::new();

        for i in 1..8 {
            message_service.send_message(Message {
                id: i,
                sender: "alice".to_string(),
                content: format!("Message number {}", i),
            }).await;
        }

        let group = message_service.create_group(4).await.unwrap();

        assert_eq!(group.messages.len(), 4);
        assert_eq!(message_service.pending_messages_count().await, 3);
    }

    #[tokio::test]
    async fn test_finalize_marks_seen() {
        let router = TxRouter::new();

        router.submit(Transaction {
            id: 10,
            wallet: "alice".into(),
            value: 100,
        }).await;

        let batch = router.build_batch(10).await.unwrap();

        router.finalize_batch(batch).await;

        router.submit(Transaction {
            id: 10,
            wallet: "alice".into(),
            value: 100,
        }).await;

        assert_eq!(router.pending_count().await, 0);
    }

    #[tokio::test]
    async fn test_failed_tracking() {
        let router = TxRouter::new();

        router.mark_failed(99).await;

        assert_eq!(router.failed_count().await, 1);
    }

    #[tokio::test]
    async fn test_concurrent_submissions() {
        let router = TxRouter::new();

        let mut handles = vec![];

        for i in 0..100 {
            let r = router.clone();

            handles.push(task::spawn(async move {
                r.submit(Transaction {
                    id: i,
                    wallet: "user".into(),
                    value: i,
                }).await;
            }));
        }

        for h in handles {
            h.await.unwrap();
        }

        assert_eq!(router.pending_count().await, 100);
    }    
}
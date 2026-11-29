use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use sqlx::SqlitePool;
use std::sync::{Arc as StdArc, Mutex};
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use test_cekernel::{app, setup_db};

/// A tracing layer that records event messages to a shared buffer.
struct EventCapture {
    buf: StdArc<Mutex<Vec<String>>>,
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for EventCapture {
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        use tracing::field::Visit;
        struct MsgVisitor(String);
        impl Visit for MsgVisitor {
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                if field.name() == "message" {
                    self.0 = format!("{:?}", value);
                }
            }
        }
        let mut visitor = MsgVisitor(String::new());
        event.record(&mut visitor);
        let level = *event.metadata().level();
        let entry = format!("[{}] {}", level, visitor.0);
        self.buf.lock().unwrap().push(entry);
    }
}

#[tokio::test]
async fn test_db_error_is_logged() {
    let log_buf: StdArc<Mutex<Vec<String>>> = StdArc::new(Mutex::new(Vec::new()));
    let subscriber = tracing_subscriber::registry().with(EventCapture {
        buf: log_buf.clone(),
    });
    let _guard = tracing::subscriber::set_default(subscriber);

    // Use a pool that will fail on query (closed pool)
    let pool = SqlitePool::connect("sqlite::memory:")
        .await
        .expect("Failed to connect");
    setup_db(&pool).await;
    let router = app(pool.clone());

    // Close the pool to force DB errors
    pool.close().await;

    let res = router
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/todos")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

    // Verify that the error was logged via tracing
    let logs = log_buf.lock().unwrap();
    assert!(
        logs.iter()
            .any(|l| l.contains("ERROR") && l.contains("Failed to fetch todos")),
        "Expected ERROR log containing 'Failed to fetch todos', got: {:?}",
        *logs
    );
}

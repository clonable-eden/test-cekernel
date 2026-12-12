use std::sync::{Arc, Mutex};

use laravel::testing::prelude::*;
use tracing_subscriber::layer::SubscriberExt;

/// A tracing layer that records event messages to a shared buffer.
struct EventCapture {
    buf: Arc<Mutex<Vec<String>>>,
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

fn capture_events() -> (Arc<Mutex<Vec<String>>>, tracing::subscriber::DefaultGuard) {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let subscriber = tracing_subscriber::registry().with(EventCapture { buf: buf.clone() });
    let guard = tracing::subscriber::set_default(subscriber);
    (buf, guard)
}

#[laravel::test(app = app::testing::with_unreachable_database)]
async fn test_db_error_is_logged(app: Application) {
    let (log_buf, _guard) = capture_events();

    app.get("/todos").await.assert_status(500);

    let logs = log_buf.lock().unwrap();
    assert!(
        logs.iter()
            .any(|l| l.contains("ERROR") && l.contains("Failed to fetch todos")),
        "Expected ERROR log containing 'Failed to fetch todos', got: {:?}",
        *logs
    );
}

#[laravel::test]
async fn test_request_is_logged(app: Application) {
    let (log_buf, _guard) = capture_events();

    app.get("/todos").await.assert_ok();

    let logs = log_buf.lock().unwrap();
    assert!(
        logs.iter().any(|l| l.contains("GET /todos 200")),
        "Expected a request log for 'GET /todos 200', got: {:?}",
        *logs
    );
}

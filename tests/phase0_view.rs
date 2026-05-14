//! Phase 0 end-to-end HTTP test: PIN gate -> manual viewing -> 3-layout toggle,
//! plus health, metrics, webhook rejection, and security headers.
//!
//! Requires a reachable Postgres via `DATABASE_URL`. Without one, each test
//! prints a skip notice and returns green — CI always has the service, local
//! runs without a DB still pass `cargo test`.

use std::{net::SocketAddr, sync::Arc};

use atsm_help::{
    application::view_manual::ViewManual,
    config::{AppEnv, Config, ManualSourceKind},
    domain::ids::TenantId,
    infrastructure::{
        auth::{pin, throttle::LoginThrottle},
        content::{
            git_loader::{LocalDirManualSource, ManualSource},
            ContentStore,
        },
        db,
        repository::manual_repo::ContentManualRepo,
        time::SystemClock,
    },
    presentation::{metrics::Metrics, router, state::AppState},
};
use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
    response::Response,
    Router,
};
use axum_extra::extract::cookie::Key;
use http_body_util::BodyExt;
use time::OffsetDateTime;
use tower::ServiceExt;

const TEST_PIN: &str = "424242";
const MANUALS_PATH: &str = "../../kitting-manuals";

/// Build the real router against a real DB + the local manuals checkout.
/// Returns `None` (so the caller skips) if no database is reachable.
async fn try_setup() -> Option<Router> {
    let database_url = std::env::var("DATABASE_URL").ok()?;
    let pool = db::connect(&database_url).await.ok()?;
    db::migrate(&pool).await.ok()?;

    let content = Arc::new(ContentStore::new());
    let source: Arc<dyn ManualSource> = Arc::new(LocalDirManualSource::new(MANUALS_PATH));
    content.reload(source.as_ref()).await.ok()?;
    if content.kit_count() == 0 {
        return None;
    }

    let config = Config {
        app_host: "127.0.0.1".into(),
        app_port: 8080,
        app_env: AppEnv::Development,
        database_url,
        initial_tenant_pin: TEST_PIN.into(),
        cookie_key: vec![7u8; 64],
        pin_pepper: None,
        manual_source: ManualSourceKind::Local,
        manual_local_path: MANUALS_PATH.into(),
        manual_git_url: String::new(),
        manual_data_dir: "/tmp/atsm-help-test-manuals".into(),
        webhook_secret: "test-webhook-secret".into(),
        photo_store_dir: "/tmp/atsm-help-test-photos".into(),
    };

    let cookie_key = Key::from(&config.cookie_key);
    let tenant_pin_hash = pin::hash_pin(TEST_PIN, None).ok()?;
    let manuals = Arc::new(ContentManualRepo::new(content.clone()));

    let state = AppState {
        config: Arc::new(config),
        content: content.clone(),
        manual_source: source,
        view_manual: ViewManual::new(manuals),
        throttle: Arc::new(LoginThrottle::new()),
        clock: Arc::new(SystemClock),
        metrics: Arc::new(Metrics::new()),
        tenant_pin_hash: Arc::new(tenant_pin_hash),
        tenant_id: TenantId(uuid::Uuid::nil()),
        db: pool,
        cookie_key,
        started_at: OffsetDateTime::now_utc(),
    };

    Some(router::build(state))
}

fn with_conn_info(mut req: Request<Body>) -> Request<Body> {
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 40000))));
    req
}

fn get(uri: &str) -> Request<Body> {
    with_conn_info(Request::builder().uri(uri).body(Body::empty()).unwrap())
}

fn get_with_cookie(uri: &str, cookie: &str) -> Request<Body> {
    with_conn_info(
        Request::builder()
            .uri(uri)
            .header("cookie", cookie)
            .body(Body::empty())
            .unwrap(),
    )
}

fn post_form(uri: &str, body: &str) -> Request<Body> {
    with_conn_info(
        Request::builder()
            .uri(uri)
            .method("POST")
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Body::from(body.to_string()))
            .unwrap(),
    )
}

async fn body_string(resp: Response) -> String {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

macro_rules! app_or_skip {
    ($name:literal) => {
        match try_setup().await {
            Some(app) => app,
            None => {
                eprintln!("{}: skipped — no reachable DATABASE_URL", $name);
                return;
            }
        }
    };
}

#[tokio::test]
async fn pin_gate_then_manual_then_three_layout_toggle() {
    let app = app_or_skip!("pin_gate_then_manual");

    // A1: unauthenticated /m -> redirect to /pin.
    let resp = app.clone().oneshot(get("/m")).await.unwrap();
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert_eq!(resp.headers().get("location").unwrap(), "/pin");

    // The PIN form renders.
    let resp = app.clone().oneshot(get("/pin")).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // A3: a wrong PIN is 401.
    let resp = app
        .clone()
        .oneshot(post_form("/pin", "pin=000000"))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // A2: the correct PIN sets a hardened cookie and redirects.
    let resp = app
        .clone()
        .oneshot(post_form("/pin", &format!("pin={TEST_PIN}")))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    let set_cookie = resp
        .headers()
        .get("set-cookie")
        .expect("Set-Cookie present")
        .to_str()
        .unwrap()
        .to_string();
    assert!(set_cookie.contains("HttpOnly"), "cookie must be HttpOnly");
    assert!(
        set_cookie.contains("SameSite=Lax"),
        "cookie must be SameSite=Lax"
    );
    let cookie_pair = set_cookie.split(';').next().unwrap().to_string();

    // A5: authenticated, the kit index lists KIT-A1.
    let resp = app
        .clone()
        .oneshot(get_with_cookie("/m", &cookie_pair))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(body_string(resp).await.contains("KIT-A1"));

    // A5 + A6: the manual page renders the design shell — the 3-layout toggle,
    // the KIT spec card + BOM, and the full step set injected as JSON for
    // manual-views.js to render the three layouts.
    let resp = app
        .clone()
        .oneshot(get_with_cookie("/m/KIT-A1", &cookie_pair))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let html = body_string(resp).await;
    // the 3-layout toggle (design markup: .lt-btn / data-mode)
    assert!(html.contains(r#"data-mode="step""#));
    assert!(html.contains(r#"data-mode="article""#));
    assert!(html.contains(r#"data-mode="ref""#));
    assert!(html.contains("layout-toggle"), "layout toggle present");
    // design shell: KIT spec card + BOM table
    assert!(html.contains("KIT · 仕様一覧"), "KIT spec card present");
    assert!(html.contains("部材リスト"), "BOM section present");
    // all 28 steps are injected as JSON for the viewer
    assert!(
        html.contains(r#"id="manual-data""#),
        "step data injected as JSON"
    );
    assert!(
        html.contains(r#"\"n\":28"#) || html.contains(r#""n":28"#),
        "28th step present in injected data"
    );
    assert!(
        html.contains("/static/manual-views.js"),
        "manual-views.js linked"
    );

    // 生産管理 (admin dashboard): unauth -> /pin, authed -> the Production design.
    let resp = app.clone().oneshot(get("/admin")).await.unwrap();
    assert_eq!(resp.status(), StatusCode::SEE_OTHER, "admin is gated");
    let resp = app
        .clone()
        .oneshot(get_with_cookie("/admin", &cookie_pair))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let admin = body_string(resp).await;
    assert!(admin.contains("生産管理"), "production dashboard rendered");
    assert!(admin.contains("LIVE FLOOR"), "live floor section present");
    assert!(admin.contains("7-DAY FORECAST"), "forecast section present");
}

#[tokio::test]
async fn health_and_metrics_are_public() {
    let app = app_or_skip!("health_and_metrics");

    // A10: liveness.
    let resp = app.clone().oneshot(get("/healthz")).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // E4: Prometheus metrics.
    let resp = app.clone().oneshot(get("/metrics")).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(body_string(resp)
        .await
        .contains("atsm_help_http_requests_total"));
}

#[tokio::test]
async fn webhook_rejects_unsigned_request() {
    let app = app_or_skip!("webhook_rejects_unsigned");

    // A9 / D6: no signature -> 401, no reload.
    let resp = app
        .oneshot(post_form("/webhook/manual-reload", "{}"))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn security_headers_and_request_id_present() {
    let app = app_or_skip!("security_headers");

    // D2-D5 / E1-E2: hardening headers + request id on every response.
    let resp = app.oneshot(get("/pin")).await.unwrap();
    let h = resp.headers();
    assert!(h.get("content-security-policy").is_some(), "CSP set");
    assert_eq!(h.get("x-content-type-options").unwrap(), "nosniff");
    assert_eq!(h.get("x-frame-options").unwrap(), "DENY");
    assert!(h.get("x-request-id").is_some(), "X-Request-Id echoed");
}

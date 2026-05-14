//! Lightweight Prometheus metrics — hand-rolled with atomics to avoid a metrics
//! crate dependency. Exposed at `GET /metrics` in the Prometheus text format.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub struct Metrics {
    started: Instant,
    requests_total: AtomicU64,
    responses_2xx: AtomicU64,
    responses_3xx: AtomicU64,
    responses_4xx: AtomicU64,
    responses_5xx: AtomicU64,
    webhook_reloads_total: AtomicU64,
    webhook_rejected_total: AtomicU64,
    pin_failures_total: AtomicU64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            requests_total: AtomicU64::new(0),
            responses_2xx: AtomicU64::new(0),
            responses_3xx: AtomicU64::new(0),
            responses_4xx: AtomicU64::new(0),
            responses_5xx: AtomicU64::new(0),
            webhook_reloads_total: AtomicU64::new(0),
            webhook_rejected_total: AtomicU64::new(0),
            pin_failures_total: AtomicU64::new(0),
        }
    }
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_request(&self) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_response(&self, status: u16) {
        let bucket = match status {
            200..=299 => &self.responses_2xx,
            300..=399 => &self.responses_3xx,
            400..=499 => &self.responses_4xx,
            _ => &self.responses_5xx,
        };
        bucket.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_webhook_reload(&self) {
        self.webhook_reloads_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_webhook_rejected(&self) {
        self.webhook_rejected_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_pin_failure(&self) {
        self.pin_failures_total.fetch_add(1, Ordering::Relaxed);
    }

    /// Render the Prometheus text exposition format.
    pub fn render(&self) -> String {
        let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
        let uptime = self.started.elapsed().as_secs();
        format!(
            "# HELP atsm_help_uptime_seconds Process uptime.\n\
             # TYPE atsm_help_uptime_seconds gauge\n\
             atsm_help_uptime_seconds {uptime}\n\
             # HELP atsm_help_http_requests_total Total HTTP requests received.\n\
             # TYPE atsm_help_http_requests_total counter\n\
             atsm_help_http_requests_total {}\n\
             # HELP atsm_help_http_responses_total HTTP responses by status class.\n\
             # TYPE atsm_help_http_responses_total counter\n\
             atsm_help_http_responses_total{{class=\"2xx\"}} {}\n\
             atsm_help_http_responses_total{{class=\"3xx\"}} {}\n\
             atsm_help_http_responses_total{{class=\"4xx\"}} {}\n\
             atsm_help_http_responses_total{{class=\"5xx\"}} {}\n\
             # HELP atsm_help_webhook_reloads_total Successful manual-reload webhooks.\n\
             # TYPE atsm_help_webhook_reloads_total counter\n\
             atsm_help_webhook_reloads_total {}\n\
             # HELP atsm_help_webhook_rejected_total Rejected (bad-signature) webhooks.\n\
             # TYPE atsm_help_webhook_rejected_total counter\n\
             atsm_help_webhook_rejected_total {}\n\
             # HELP atsm_help_pin_failures_total Failed PIN-gate attempts.\n\
             # TYPE atsm_help_pin_failures_total counter\n\
             atsm_help_pin_failures_total {}\n",
            g(&self.requests_total),
            g(&self.responses_2xx),
            g(&self.responses_3xx),
            g(&self.responses_4xx),
            g(&self.responses_5xx),
            g(&self.webhook_reloads_total),
            g(&self.webhook_rejected_total),
            g(&self.pin_failures_total),
        )
    }
}

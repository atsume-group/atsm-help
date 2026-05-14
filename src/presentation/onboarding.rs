//! `GET /onboarding` — new-worker onboarding. Public: reachable before the
//! PIN gate so a worker can read it on their first day.

use askama::Template;

#[derive(Template)]
#[template(path = "onboarding.html")]
pub struct OnboardingTemplate;

pub async fn index() -> OnboardingTemplate {
    OnboardingTemplate
}

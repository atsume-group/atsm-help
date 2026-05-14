//! `GET /` — the public project brief (the `Index.html` design, ported to
//! Askama). No auth: this is the pitch page anyone can read.

use askama::Template;

#[derive(Template)]
#[template(path = "landing.html")]
pub struct LandingTemplate;

pub async fn index() -> LandingTemplate {
    LandingTemplate
}

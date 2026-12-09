//! Testimonials for Laravel for Rust: name, role, company, avatar, rating, a translatable
//! content, an order and an active flag, with `active`/`ordered` scopes and locale fallback.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::db::Builder;
use laravel::foundation::ServiceProvider;
use laravel::model::model;
use laravel::time::Timestamp;

mod translations;

pub use translations::{Locales, Translations};

/// A customer testimonial. Only `content` is translatable.
#[model(table = "testimonials")]
pub struct Testimonial {
    pub id: i64,
    pub name: String,
    pub role: Option<String>,
    pub company: Option<String>,
    /// Avatar path or URL, free text.
    pub avatar: Option<String>,
    pub content: Translations,
    /// Usually 1 to 5; not validated, like the PHP package.
    pub rating: Option<i32>,
    pub order: i32,
    pub is_active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// The `active` and `ordered` scopes, chainable on any testimonial query.
pub trait TestimonialScopes {
    /// Only active testimonials.
    #[must_use]
    fn active(self) -> Self;
    /// By the `order` column, ascending.
    #[must_use]
    fn ordered(self) -> Self;
}

impl TestimonialScopes for Builder<Testimonial> {
    fn active(self) -> Self {
        self.filter(Testimonial::is_active.eq(true))
    }

    fn ordered(self) -> Self {
        self.order_by(Testimonial::order.asc())
    }
}

impl Testimonial {
    /// `Testimonial::query().active()`.
    pub fn active() -> Builder<Self> {
        Self::query().active()
    }

    /// `Testimonial::query().ordered()`.
    pub fn ordered() -> Builder<Self> {
        Self::query().ordered()
    }
}

/// Registers the [`Locales`] config and the testimonials migration.
pub struct TestimonialServiceProvider;

impl ServiceProvider for TestimonialServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(Locales::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");

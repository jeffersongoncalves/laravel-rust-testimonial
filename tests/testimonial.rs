use laravel::config::Env;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_rust_testimonial::{
    Locales, Testimonial, TestimonialScopes, TestimonialServiceProvider, Translations,
};

fn app(extra: &[(&str, &str)]) -> Application {
    let mut env = vec![
        ("APP_ENV".to_owned(), "testing".to_owned()),
        ("DB_CONNECTION".to_owned(), "primary".to_owned()),
        ("DATABASE_URL".to_owned(), "sqlite::memory:".to_owned()),
    ];
    env.extend(
        extra
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned())),
    );
    Application::configure()
        .replace_env(Env::from_iter(env))
        .with_providers(|providers| {
            providers.add(TestimonialServiceProvider);
        })
        .refresh_database()
        .create()
}

async fn testimonial(
    content: Translations,
    order: i32,
    is_active: bool,
) -> laravel::Result<Testimonial> {
    create!(Testimonial {
        name: "John Doe",
        role: None::<String>,
        company: None::<String>,
        avatar: None::<String>,
        content,
        rating: None::<i32>,
        order,
        is_active,
    })
    .await
}

async fn reload(created: Testimonial) -> laravel::Result<Testimonial> {
    Ok(Testimonial::find(created.id).await?.expect("stored"))
}

#[tokio::test]
async fn stores_and_retrieves_translated_content_per_locale() {
    app(&[])
        .scope(async || {
            let t = reload(
                testimonial(
                    Translations::from([("en", "Great service!"), ("pt_BR", "Ótimo serviço!")]),
                    0,
                    true,
                )
                .await?,
            )
            .await?;
            assert_eq!(t.content.translate("en"), Some("Great service!"));
            assert_eq!(t.content.translate("pt_BR"), Some("Ótimo serviço!"));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn falls_back_to_the_fallback_locale() {
    app(&[("APP_FALLBACK_LOCALE", "en")])
        .scope(async || {
            let t =
                reload(testimonial(Translations::from([("en", "Great service!")]), 0, true).await?)
                    .await?;
            assert_eq!(t.content.translate("pt_BR"), Some("Great service!"));
            assert_eq!(t.content.get("pt_BR"), None);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn keeps_name_role_company_rating_order_and_active_as_plain_columns() {
    app(&[])
        .scope(async || {
            let created = create!(Testimonial {
                name: "John Doe",
                role: Some("CEO"),
                company: Some("Acme Inc."),
                avatar: Some("avatars/john.png"),
                content: Translations::from([("en", "Great service!")]),
                rating: Some(5),
                order: 3,
                is_active: true,
            })
            .await?;
            let t = reload(created).await?;
            assert_eq!(t.name, "John Doe");
            assert_eq!(t.role.as_deref(), Some("CEO"));
            assert_eq!(t.company.as_deref(), Some("Acme Inc."));
            assert_eq!(t.avatar.as_deref(), Some("avatars/john.png"));
            assert_eq!((t.rating, t.order, t.is_active), (Some(5), 3, true));
            assert!(t.created_at.is_some());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn allows_role_company_avatar_and_rating_to_be_null() {
    app(&[])
        .scope(async || {
            let t =
                reload(testimonial(Translations::from([("en", "Nice")]), 0, true).await?).await?;
            assert_eq!(
                (t.role, t.company, t.avatar, t.rating),
                (None, None, None, None)
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn scopes_active_testimonials() {
    app(&[])
        .scope(async || {
            testimonial(Translations::from([("en", "On")]), 0, true).await?;
            testimonial(Translations::from([("en", "Off")]), 0, false).await?;
            assert_eq!(Testimonial::active().count().await?, 1);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn scopes_testimonials_ordered_by_the_order_column() {
    app(&[])
        .scope(async || {
            let second = testimonial(Translations::from([("en", "Second")]), 2, true).await?;
            let first = testimonial(Translations::from([("en", "First")]), 1, true).await?;
            testimonial(Translations::from([("en", "Hidden")]), 0, false).await?;
            let ids: Vec<i64> = Testimonial::active()
                .ordered()
                .pluck(Testimonial::id)
                .await?;
            assert_eq!(ids, [first.id, second.id]);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn registers_the_locales_config() {
    app(&[("APP_AVAILABLE_LOCALES", "en,pt_BR")])
        .scope(async || {
            let locales = Locales::current();
            assert_eq!(locales.available, ["en", "pt_BR"]);
            assert_eq!(locales.fallback, "en");
        })
        .await;
}

#[tokio::test]
async fn registers_the_migration_and_creates_the_table() {
    app(&[])
        .scope(async || Testimonial::query().count().await)
        .await
        .unwrap();
}

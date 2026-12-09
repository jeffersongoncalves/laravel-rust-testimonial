![Laravel Rust Testimonial](banners/laravel-rust-testimonial.png)

# Laravel Rust Testimonial

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-testimonial?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-testimonial/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-testimonial/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-testimonial/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-testimonial?style=flat-square)](LICENSE.md)

Customer testimonials for [Laravel for Rust](https://laravel.com/rust):

- **Testimonials** in a `testimonials` table: name, optional role, company, avatar and rating, an `order` and an `is_active` flag.
- **Translatable content**, stored as a JSON locale map (`{"en":"..","pt_BR":".."}`), the same format as the PHP package, so a database shared with the PHP app reads the same. Name, role and company are not translated.
- **Locale fallback**: the requested locale, then `APP_FALLBACK_LOCALE`, then any non-empty translation.
- **Scopes**: `active()` and `ordered()`, chainable.

Rust port of [jeffersongoncalves/laravel-testimonial](https://github.com/jeffersongoncalves/laravel-testimonial).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-testimonial = "0.1"
```

```rust
providers.add(laravel_rust_testimonial::TestimonialServiceProvider);
```

The provider registers the `testimonials` migration and the locales config. Run the app's migrations.

| Env | Default | |
|---|---|---|
| `APP_AVAILABLE_LOCALES` | empty | Comma list of the locales you translate into, such as `en,pt_BR` |
| `APP_LOCALE` | `en` | The only locale when `APP_AVAILABLE_LOCALES` is empty |
| `APP_FALLBACK_LOCALE` | `en` | Tried when the requested locale has no text |

## Usage

```rust
use laravel::model::create;
use laravel_rust_testimonial::{Locales, Testimonial, TestimonialScopes, Translations};

create!(Testimonial {
    name: "John Doe",
    role: Some("CEO"),
    company: Some("Acme Inc."),
    avatar: Some("avatars/john.png"),
    content: Translations::from([("en", "Great service!"), ("pt_BR", "Ótimo serviço!")]),
    rating: Some(5),
    order: 1,
    is_active: true,
}).await?;

for testimonial in Testimonial::active().ordered().get().await? {
    testimonial.content.translate("pt_BR");   // Some("Ótimo serviço!"), with fallback
    testimonial.content.get("es");            // None: exact locale only
}

Locales::current().available;                 // ["en", "pt_BR"] from APP_AVAILABLE_LOCALES
```

`Translations` also has `set(locale, text)`, `locales()` and `translate_with(locale, fallback)`. `Testimonial::query()` gives the full query builder; `TestimonialScopes` adds `.active()` and `.ordered()` to it.

## Differences from the PHP package

- spatie/laravel-translatable is replaced by the `Translations` type: same JSON storage, `translate(locale)` instead of `getTranslation()`. No automatic "current locale" (Laravel for Rust has no app locale): pass the locale.
- The table name is fixed (`testimonials`); PHP lets you rename it in config.
- `available_locales` comes from the `APP_AVAILABLE_LOCALES` env (comma list) instead of the `app.available_locales` config array.
- `avatar` is a plain nullable string, as in PHP: store a path or URL; it is not tied to a disk.
- No model factory; create testimonials with `create!`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).

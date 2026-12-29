use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::contracts::OrderRequestResponse;

#[laravel::input]
#[validate(anyone)]
pub struct OrderRequestInput {
    #[validate(min_value(1))]
    product_id: Option<i64>,
    #[serde(alias = "slug")]
    #[validate(max_length(255))]
    product_slug: Option<String>,
    #[serde(alias = "name")]
    #[validate(required, max_length(255))]
    customer_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, max_length(50))]
    phone: String,
    #[serde(alias = "country_code")]
    #[validate(max_length(10))]
    phone_country_code: Option<String>,
    #[validate(max_length(5000))]
    notes: Option<String>,
    #[validate(min_value(1), max_value(20))]
    quantity: Option<i64>,
    /// Honeypot field. It is never persisted and must remain empty.
    #[validate(max_length(255))]
    website: Option<String>,
}

#[derive(db::FromRow)]
struct ProductSnapshot {
    id: i64,
    sku: String,
    name: String,
    price_minor: Option<i64>,
    price_type: String,
    currency: String,
    availability: String,
    stock_status: String,
}

fn validation_error(field: &str, message: &str) -> laravel::Error {
    let mut errors = laravel::validation::InvalidInput::new();
    errors.add(field, message);
    errors.into()
}

fn valid_country_code(code: &str) -> bool {
    let Some(digits) = code.strip_prefix('+') else {
        return false;
    };
    !digits.is_empty()
        && digits.len() <= 3
        && !digits.starts_with('0')
        && digits.bytes().all(|digit| digit.is_ascii_digit())
        && (digits.len() > 1 || matches!(digits, "1" | "7"))
}

fn normalize_national_number(
    country_code: &str,
    national_number: &str,
) -> Result<String, (&'static str, &'static str)> {
    let code_digits = country_code.strip_prefix('+').unwrap_or(country_code);
    if national_number.is_empty()
        || national_number.chars().any(|character| {
            !(character.is_ascii_digit() || matches!(character, ' ' | '\t' | '-' | '(' | ')' | '.'))
        })
    {
        return Err((
            "phone",
            "Enter a valid phone number using digits and optional spaces, dots, dashes, or parentheses.",
        ));
    }

    let digits: String = national_number
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();
    if digits.len() < 7 || digits.len() > 14 || code_digits.len() + digits.len() > 15 {
        return Err((
            "phone",
            "Enter a valid phone number with 7 to 15 digits including the country code.",
        ));
    }
    if code_digits == "1"
        && (digits.len() != 10
            || !digits
                .as_bytes()
                .first()
                .is_some_and(|digit| matches!(*digit, b'2'..=b'9')))
    {
        return Err(("phone", "Enter a valid 10-digit USA/Canada phone number."));
    }

    Ok(format!("+{code_digits}{digits}"))
}

fn normalize_phone(
    phone: &str,
    country_code: Option<&str>,
) -> Result<String, (&'static str, &'static str)> {
    let phone = phone.trim();
    if phone.is_empty() {
        return Err(("phone", "Enter your phone number."));
    }

    if let Some(code) = country_code
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !valid_country_code(code) {
            return Err((
                "phone_country_code",
                "Enter a valid country code such as +1, +44, or +91.",
            ));
        }
        if phone.starts_with('+') {
            return Err((
                "phone",
                "Enter only the remaining number after the country code.",
            ));
        }
        return normalize_national_number(code, phone);
    }

    if let Some(international) = phone.strip_prefix('+') {
        if let Some(separator) = international.find(|character: char| !character.is_ascii_digit()) {
            let code = format!("+{}", &international[..separator]);
            if !valid_country_code(&code) {
                return Err((
                    "phone",
                    "Enter a valid country code such as +1, +44, or +91.",
                ));
            }
            return normalize_national_number(&code, &international[separator..]);
        }

        // Also accept an unseparated USA/Canada number, while requiring other
        // international customers to use the explicit country-code field.
        if let Some(national) = international.strip_prefix('1')
            && let Ok(normalized) = normalize_national_number("+1", national)
        {
            return Ok(normalized);
        }
        return Err((
            "phone",
            "Use the country-code field and enter only the remaining number.",
        ));
    }

    // National-only API requests retain the USA default used by the form.
    normalize_national_number("+1", phone)
}

/// Create a no-payment order request. Product and price data always come from
/// the published database row; browser-supplied prices are never accepted.
pub async fn store(
    Valid(form): Valid<OrderRequestInput>,
) -> laravel::Result<Json<OrderRequestResponse>> {
    if form
        .website
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        invalid!(website => "The request could not be processed.");
    }

    if form.product_id.is_none()
        && form
            .product_slug
            .as_deref()
            .is_none_or(|value| value.trim().is_empty())
    {
        invalid!(product_slug => "Choose a product to order.");
    }

    if form.customer_name.trim().len() < 2 || form.customer_name.chars().any(char::is_control) {
        return Err(validation_error(
            "customer_name",
            "Enter your full name using at least 2 characters.",
        ));
    }
    if form.notes.as_deref().is_some_and(|notes| {
        notes
            .chars()
            .any(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
    }) {
        return Err(validation_error(
            "notes",
            "Notes contain unsupported control characters.",
        ));
    }
    let phone = match normalize_phone(&form.phone, form.phone_country_code.as_deref()) {
        Ok(phone) => phone,
        Err((field, message)) => return Err(validation_error(field, message)),
    };

    let order_number = format!("SF-{}", laravel::str::random(16));
    let response = db::transaction(async |_tx| {
        let mut query = db::table("products").filter(col("status").eq("published"));
        if let Some(id) = form.product_id {
            query = query.filter(col("id").eq(id));
        }
        if let Some(slug) = form
            .product_slug
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            query = query.filter(col("slug").eq(slug));
        }

        let product: Option<ProductSnapshot> = query.first().await?;
        let Some(product) = product else {
            invalid!(product_slug => "This product is not available for order requests.");
        };

        if product.availability != "available" || product.stock_status == "out_of_stock" {
            invalid!(product_slug => "This product is not currently available for order requests.");
        }

        let unit_price_minor = match product.price_type.as_str() {
            // The foundation schema requires a numeric snapshot. Zero represents
            // an unpriced request; the CMS labels it as price to be confirmed.
            "call_for_price" => 0,
            "fixed" => match product.price_minor {
                Some(price) => price,
                None => invalid!(product_slug => "This product needs a confirmed price."),
            },
            _ => {
                invalid!(product_slug => "This product cannot be ordered right now.");
            }
        };
        if unit_price_minor < 0 {
            invalid!(product_slug => "This product has an invalid price.");
        }

        let quantity = form.quantity.unwrap_or(1);
        let Some(line_total_minor) = unit_price_minor.checked_mul(quantity) else {
            invalid!(quantity => "The requested quantity is too large.");
        };
        let now = laravel::now();
        let order_id = db::table("orders")
            .insert_get_id(
                db::values! {
                    order_number: order_number.clone(),
                    customer_name: form.customer_name.clone(),
                    email: form.email.clone(),
                    phone: Some(phone.clone()),
                    fulfilment_method: "to_be_arranged",
                    shipping_address_line1: None::<String>,
                    shipping_address_line2: None::<String>,
                    shipping_city: None::<String>,
                    shipping_region: None::<String>,
                    shipping_postal_code: None::<String>,
                    shipping_country: None::<String>,
                    notes: form.notes.clone(),
                    status: "pending_review",
                    payment_status: "pending",
                    subtotal_minor: line_total_minor,
                    shipping_minor: 0,
                    tax_minor: 0,
                    total_minor: line_total_minor,
                    currency: product.currency.clone(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                },
                "id",
            )
            .await?;

        db::table("order_items")
            .insert(db::values! {
                order_id: order_id,
                product_id: product.id,
                sku: product.sku.clone(),
                product_name: product.name.clone(),
                unit_price_minor: unit_price_minor,
                quantity: quantity,
                line_total_minor: line_total_minor,
                created_at: now.clone(),
                updated_at: now.clone(),
            })
            .await?;

        Ok(OrderRequestResponse {
            order_number,
            status: "pending_review".to_owned(),
            product_name: product.name,
            quantity,
            total_minor: line_total_minor,
            currency: product.currency,
        })
    })
    .await?;

    Ok(Json(response))
}

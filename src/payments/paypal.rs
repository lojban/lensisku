use super::dto::{
    CancelSubscriptionRequestDto, CreateSubscriptionRequest, PayPalLink, PayPalSubscriptionDto,
};
use super::PaymentProvider;
use crate::error::AppError;
use async_trait::async_trait;
use once_cell::sync::Lazy;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::sync::Mutex;
use utoipa::ToSchema;

pub fn format_cents(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

const PAYPAL_API_URL: &str = "https://api.paypal.com";
const PAYPAL_SANDBOX_API_URL: &str = "https://api.sandbox.paypal.com";

// PayPal Webhook Event Types for Subscriptions
pub const PAYPAL_EVENT_SUB_ACTIVATED: &str = "BILLING.SUBSCRIPTION.ACTIVATED";
pub const PAYPAL_EVENT_SUB_CANCELLED: &str = "BILLING.SUBSCRIPTION.CANCELLED";
pub const PAYPAL_EVENT_SUB_EXPIRED: &str = "BILLING.SUBSCRIPTION.EXPIRED";
pub const PAYPAL_EVENT_SUB_SUSPENDED: &str = "BILLING.SUBSCRIPTION.SUSPENDED";
pub const PAYPAL_EVENT_SUB_PAYMENT_FAILED: &str = "BILLING.SUBSCRIPTION.PAYMENT.FAILED";
pub const PAYPAL_EVENT_PAYMENT_SALE_COMPLETED: &str = "PAYMENT.SALE.COMPLETED";

pub struct PayPalProvider {
    client: reqwest::Client,
    client_id: String,
    client_secret: String,
    sandbox_mode: bool,
}

#[derive(Debug, Serialize)]
struct CreateOrderRequest<'a> {
    intent: &'a str,
    purchase_units: Vec<PurchaseUnit>,
}

#[derive(Debug, Serialize)]
struct PurchaseUnit {
    amount: Amount,
    custom_id: String,
}

#[derive(Debug, Serialize)]
struct Amount {
    currency_code: String,
    value: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct PayPalOrder {
    pub id: String,
    pub links: Vec<PayPalLink>,
}

#[derive(Deserialize)]
struct CaptureResponse {
    #[serde(flatten)]
    order: PayPalOrder,
    status: String,
    purchase_units: Vec<CapturedUnit>,
}

#[derive(Deserialize)]
struct CapturedUnit {
    payments: UnitPayments,
}

#[derive(Deserialize)]
struct UnitPayments {
    captures: Vec<Capture>,
}

#[derive(Deserialize)]
struct Capture {
    status: String,
    amount: super::dto::PayPalMoneyDto,
}

impl CaptureResponse {
    // Checkout creates exactly one purchase unit and requests a single full capture.
    fn completed(
        self,
        expected_id: &str,
    ) -> Result<(PayPalOrder, super::dto::PayPalMoneyDto), AppError> {
        let [unit] = self.purchase_units.as_slice() else {
            return Err(ext("purchase units"));
        };
        let [capture] = unit.payments.captures.as_slice() else {
            return Err(ext("captures"));
        };
        if self.order.id != expected_id
            || self.status != "COMPLETED"
            || capture.status != "COMPLETED"
        {
            return Err(ext("unconfirmed payment"));
        }
        Ok((
            self.order,
            super::dto::PayPalMoneyDto {
                value: capture.amount.value.clone(),
                currency_code: capture.amount.currency_code.clone(),
            },
        ))
    }
}

static CERT_CACHE: Lazy<Mutex<HashMap<String, String>>> = Lazy::new(|| Mutex::new(HashMap::new()));

impl PayPalProvider {
    pub fn shared() -> Result<&'static Self, AppError> {
        static SHARED: OnceLock<PayPalProvider> = OnceLock::new();
        if let Some(provider) = SHARED.get() {
            return Ok(provider);
        }
        let provider = Self::new(
            std::env::var("PAYPAL_CLIENT_ID").unwrap_or_default(),
            std::env::var("PAYPAL_CLIENT_SECRET").unwrap_or_default(),
        )?;
        let _ = SHARED.set(provider);
        SHARED
            .get()
            .ok_or_else(|| ext("PayPal provider unavailable"))
    }

    pub fn new(client_id: String, client_secret: String) -> Result<Self, AppError> {
        let sandbox_mode = std::env::var("PAYPAL_SANDBOX_MODE")
            .unwrap_or_else(|_| "true".to_string())
            .parse()
            .unwrap_or(true);

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;

        Ok(Self {
            client,
            client_id,
            client_secret,
            sandbox_mode,
        })
    }

    fn api_url(&self) -> &str {
        if self.sandbox_mode {
            PAYPAL_SANDBOX_API_URL
        } else {
            PAYPAL_API_URL
        }
    }

    async fn download_and_cache_cert(&self, url: &str) -> Result<String, AppError> {
        use openssl::x509::X509;

        {
            let cache = CERT_CACHE.lock().await;
            if let Some(cert) = cache.get(url) {
                return Ok(cert.clone());
            }
        }

        if !url.starts_with("https://api.paypal.com/") {
            return Err(ext("Invalid certificate URL"));
        }

        // Download certificate
        let response = self.client.get(url).send().await.map_err(ext)?;
        let cert_pem = String::from_utf8(provider_body(response).await?).map_err(ext)?;

        // Validate certificate
        let cert = X509::from_pem(cert_pem.as_bytes()).map_err(ext)?;

        // Verify certificate time validity
        let now = openssl::asn1::Asn1Time::days_from_now(0).map_err(ext)?;
        let not_before = cert.not_before();
        let not_after = cert.not_after();

        use std::cmp::Ordering;

        // Compare against not_before (cert shouldn't be used before this time)
        if let Ok(ordering) = now.compare(not_before) {
            if ordering == Ordering::Less {
                return Err(ext("Certificate is not yet valid"));
            }
        }

        // Compare against not_after (cert shouldn't be used after this time)
        if let Ok(ordering) = now.compare(not_after) {
            if ordering == Ordering::Greater {
                return Err(ext("Certificate is expired"));
            }
        }

        {
            let mut cache = CERT_CACHE.lock().await;
            cache.insert(url.to_string(), cert_pem.clone());
        }

        Ok(cert_pem)
    }

    async fn get_access_token(&self) -> Result<String, AppError> {
        #[derive(Deserialize)]
        struct TokenResponse {
            access_token: String,
        }

        let request = self
            .client
            .post(format!("{}/v1/oauth2/token", self.api_url()))
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .form(&[("grant_type", "client_credentials")]);
        let token: TokenResponse = provider_json(request).await?;
        Ok(token.access_token)
    }

    pub async fn create_order(
        &self,
        amount_cents: u64,
        currency: &str,
        user_id: i32,
    ) -> Result<PayPalOrder, AppError> {
        let order_request = CreateOrderRequest {
            intent: "CAPTURE",
            purchase_units: vec![PurchaseUnit {
                amount: Amount {
                    currency_code: currency.to_uppercase(),
                    value: format_cents(amount_cents),
                },
                custom_id: user_id.to_string(),
            }],
        };
        let request = self
            .client
            .post(format!("{}/v2/checkout/orders", self.api_url()))
            .bearer_auth(self.get_access_token().await?)
            .json(&order_request);
        provider_json(request).await
    }

    pub async fn capture_order(
        &self,
        order_id: &str,
    ) -> Result<(PayPalOrder, super::dto::PayPalMoneyDto), AppError> {
        let request = self
            .client
            .post(format!(
                "{}/v2/checkout/orders/{}/capture",
                self.api_url(),
                order_id
            ))
            .header("prefer", "return=representation")
            .bearer_auth(self.get_access_token().await?);
        provider_json::<CaptureResponse>(request)
            .await?
            .completed(order_id)
    }

    pub async fn create_subscription(
        &self,
        request: &CreateSubscriptionRequest,
    ) -> Result<PayPalSubscriptionDto, AppError> {
        let request = self
            .client
            .post(format!("{}/v1/billing/subscriptions", self.api_url()))
            .bearer_auth(self.get_access_token().await?)
            .header("prefer", "return=representation")
            .json(request);
        provider_json(request).await
    }

    pub async fn get_subscription_details(
        &self,
        subscription_id: &str,
    ) -> Result<PayPalSubscriptionDto, AppError> {
        let request = self
            .client
            .get(format!(
                "{}/v1/billing/subscriptions/{}",
                self.api_url(),
                subscription_id
            ))
            .bearer_auth(self.get_access_token().await?);
        provider_json(request).await
    }

    pub async fn cancel_subscription(
        &self,
        subscription_id: &str,
        reason: &str,
    ) -> Result<(), AppError> {
        let response = self
            .client
            .post(format!(
                "{}/v1/billing/subscriptions/{}/cancel",
                self.api_url(),
                subscription_id
            ))
            .bearer_auth(self.get_access_token().await?)
            .json(&CancelSubscriptionRequestDto {
                reason: reason.to_string(),
            })
            .send()
            .await
            .map_err(ext)?;
        if response.status() == StatusCode::NO_CONTENT {
            Ok(())
        } else {
            Err(ext(response.status()))
        }
    }
}

// Never retain upstream errors or bodies in diagnostics. They can contain account
// data, access tokens, or provider URLs with identifiers.
const MAX_PROVIDER_BYTES: usize = 1024 * 1024;

async fn provider_body(mut response: reqwest::Response) -> Result<Vec<u8>, AppError> {
    check_status(response.status())?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(ext)? {
        append_chunk(&mut body, &chunk)?;
    }
    Ok(body)
}

fn append_chunk(body: &mut Vec<u8>, chunk: &[u8]) -> Result<(), AppError> {
    if chunk.len() > MAX_PROVIDER_BYTES.saturating_sub(body.len()) {
        return Err(ext("response size"));
    }
    body.extend_from_slice(chunk);
    Ok(())
}

fn check_status(status: StatusCode) -> Result<(), AppError> {
    match status {
        StatusCode::NOT_FOUND => Err(AppError::NotFound("Payment resource not found".into())),
        status if status.is_success() => Ok(()),
        _ => Err(ext(status)),
    }
}

async fn provider_json<T: serde::de::DeserializeOwned>(
    request: reqwest::RequestBuilder,
) -> Result<T, AppError> {
    let response = request.send().await.map_err(ext)?;
    let body = provider_body(response).await?;
    serde_json::from_slice(&body).map_err(ext)
}

fn webhook_message(
    payload: &str,
    transmission_id: &str,
    timestamp: &str,
    webhook_id: &str,
) -> String {
    let crc = crc32fast::hash(payload.as_bytes());
    format!("{transmission_id}|{timestamp}|{webhook_id}|{crc}")
}

#[async_trait]
impl PaymentProvider for PayPalProvider {
    async fn verify_webhook_signature(
        &self,
        payload: &str,
        signature_b64: &str,
        transmission_id: &str,
        timestamp: &str,
        cert_url: &str,
    ) -> Result<bool, AppError> {
        use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
        use openssl::sign::Verifier;
        use openssl::x509::X509;

        let webhook_id = std::env::var("PAYPAL_WEBHOOK_ID")
            .map_err(|_| "PAYPAL_WEBHOOK_ID environment variable not set")
            .map_err(ext)?;

        let message = webhook_message(payload, transmission_id, timestamp, &webhook_id);

        // Download and validate certificate
        let cert_pem = self.download_and_cache_cert(cert_url).await?;

        // Decode signature
        let signature = BASE64.decode(signature_b64).map_err(ext)?;

        // Load certificate and get public key
        let cert = X509::from_pem(cert_pem.as_bytes()).map_err(ext)?;
        let public_key = cert.public_key().map_err(ext)?;

        // Create and configure verifier
        let mut verifier =
            Verifier::new(openssl::hash::MessageDigest::sha256(), &public_key).map_err(ext)?;
        verifier.update(message.as_bytes()).map_err(ext)?;

        // Verify signature
        let result = verifier.verify(&signature).map_err(ext)?;

        Ok(result)
    }
}

fn ext<T>(_: T) -> AppError {
    AppError::ExternalService("Payment provider request failed".into())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn webhook_uses_the_entire_utf8_body() {
        let body = format!("{}語", "a".repeat(99));
        assert!(!body.is_char_boundary(100));
        assert_eq!(
            webhook_message(&body, "fixture", "time", "test"),
            format!("fixture|time|test|{}", crc32fast::hash(body.as_bytes()))
        );
    }

    #[test]
    fn upstream_errors_are_opaque_and_statuses_are_typed() {
        let err = ext("synthetic private content");
        assert!(!err.detail().contains("synthetic"));
        assert!(matches!(
            check_status(StatusCode::NOT_FOUND),
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            check_status(StatusCode::BAD_GATEWAY),
            Err(AppError::ExternalService(_))
        ));
        assert!(check_status(StatusCode::CREATED).is_ok());
    }

    #[test]
    fn provider_limit_applies_across_chunks() {
        let mut bytes = vec![0; MAX_PROVIDER_BYTES - 1];
        append_chunk(&mut bytes, b"x").unwrap();
        assert!(append_chunk(&mut bytes, b"y").is_err());
        assert_eq!(bytes.len(), MAX_PROVIDER_BYTES);
    }

    #[test]
    fn order_response_keeps_the_checkout_id_and_links() {
        let body =
            r#"{"id":"fixture","links":[{"href":"https://example.invalid","rel":"approve"}]}"#;
        let order: PayPalOrder = serde_json::from_str(body).unwrap();
        assert_eq!(order.id, "fixture");
        assert_eq!(order.links.len(), 1);
    }

    #[test]
    fn payment_diagnostics_have_no_interpolated_fields() {
        let log_call =
            fancy_regex::Regex::new(r"(?s)\b(?:error|warn|debug|info|trace)!\((.*?)\);").unwrap();
        for src in [
            include_str!("controller.rs"),
            include_str!("service.rs"),
            include_str!("paypal.rs"),
        ] {
            for call in log_call.captures_iter(src) {
                assert!(
                    !call.unwrap()[1].contains('{'),
                    "Payment diagnostics must be static"
                );
            }
        }
    }

    #[test]
    fn only_a_completed_single_capture_for_the_requested_order_can_settle() {
        let response = serde_json::json!({
            "id":"fixture","links":[],"status":"COMPLETED",
            "purchase_units":[{"payments":{"captures":[{"status":"COMPLETED","amount":{"value":"1.99","currency_code":"USD"}}]}}]
        });
        let parse = |value| {
            serde_json::from_value::<CaptureResponse>(value)
                .unwrap()
                .completed("fixture")
        };
        assert_eq!(parse(response.clone()).unwrap().1.value, "1.99");
        for (field, invalid) in [
            ("/id", serde_json::json!("different")),
            ("/status", serde_json::json!("APPROVED")),
            (
                "/purchase_units/0/payments/captures/0/status",
                serde_json::json!("PENDING"),
            ),
            ("/purchase_units/0/payments/captures", serde_json::json!([])),
            ("/purchase_units", serde_json::json!([])),
        ] {
            let mut other = response.clone();
            *other.pointer_mut(field).unwrap() = invalid;
            assert!(parse(other).is_err());
        }
    }

    #[test]
    fn formats_cents_without_binary_float_error() {
        assert_eq!(format_cents(0), "0.00");
        assert_eq!(format_cents(50), "0.50");
        assert_eq!(format_cents(100), "1.00");
        assert_eq!(format_cents(199), "1.99");
        assert_eq!(format_cents(10_000), "100.00");
    }
}

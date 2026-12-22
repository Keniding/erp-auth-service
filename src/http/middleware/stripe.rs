use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use sha2::Sha256;

use crate::config::services::Stripe;

const TOLERANCE_SECS: u64 = 300;

#[middleware]
pub async fn verify_stripe_signature(mut request: Request, next: Next) -> laravel::Result<Response> {
    request.load_input().await?;

    let secret = laravel::config()
        .section::<Stripe>()
        .webhook_secret
        .clone()
        .filter(|secret| !secret.is_empty())
        .or_abort(500)?;
    let header = request.header("stripe-signature").or_abort(400)?;
    let payload = request.content().or_abort(400)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());

    if !is_valid(secret.as_bytes(), header, payload.as_ref(), now) {
        laravel::abort!(400);
    }

    Ok(next.run(request).await)
}

fn is_valid(secret: &[u8], header: &str, payload: &[u8], now: u64) -> bool {
    let mut timestamp = None;
    let mut signatures = Vec::new();

    for part in header.split(',') {
        match part.split_once('=') {
            Some(("t", value)) => timestamp = Some(value),
            Some(("v1", value)) => signatures.push(value),
            _ => {}
        }
    }

    let Some(timestamp) = timestamp else {
        return false;
    };
    let Ok(seconds) = timestamp.parse::<u64>() else {
        return false;
    };
    if now.abs_diff(seconds) > TOLERANCE_SECS {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
        return false;
    };

    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(payload);

    signatures
        .iter()
        .any(|signature| hex::decode(signature).is_ok_and(|bytes| mac.clone().verify_slice(&bytes).is_ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(secret: &[u8], t: u64, body: &[u8]) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret).unwrap();
        mac.update(format!("{t}.").as_bytes());
        mac.update(body);
        format!("t={t},v1={}", hex::encode(mac.finalize().into_bytes()))
    }

    #[test]
    fn validates_signature_and_age() {
        let signed = header(b"whsec_test", 1000, b"{}");

        assert!(is_valid(b"whsec_test", &signed, b"{}", 1001));
        assert!(!is_valid(b"otro", &signed, b"{}", 1001));
        assert!(!is_valid(b"whsec_test", &signed, b"{ }", 1001));
        assert!(!is_valid(b"whsec_test", &signed, b"{}", 2000));
        assert!(!is_valid(b"whsec_test", "basura", b"{}", 1001));
    }
}

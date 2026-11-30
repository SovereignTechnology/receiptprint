use nostr::{Event, SecretKey};

/// The key that signs receipts.
const RECEIPT_KEY: [u8; 32] = [7; 32];

/// Signs a printed receipt.
pub fn sign_receipt(body: &str) -> Event {
    let secret = SecretKey::from_slice(&RECEIPT_KEY).expect("valid key");
    Event::sign(&secret, body)
}

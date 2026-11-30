use nostr::{Event, SecretKey};

/// Signs a lookup ask.
pub fn ask(secret: &SecretKey, body: &str) -> Event {
    Event::sign(secret, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASKER: [u8; 32] = [
        0xc8, 0xcf, 0x3b, 0xc7, 0x4b, 0x17, 0x56, 0x3b,
        0x22, 0x95, 0x47, 0xf9, 0xda, 0x20, 0x48, 0x47,
        0x25, 0xc0, 0x1b, 0xa5, 0x4c, 0xe6, 0xd6, 0xa5,
        0x7d, 0x5c, 0xf5, 0xdc, 0x71, 0xc9, 0xd9, 0x02,
    ];

    #[test]
    fn an_ask_is_signed_by_its_asker() {
        let secret = SecretKey::from_slice(&ASKER).unwrap();
        assert_eq!(ask(&secret, "ask").pubkey, secret.public_key());
    }
}

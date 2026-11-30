use nostr::{Event, SecretKey};

pub fn ask(secret: &SecretKey, body: &str) -> Event {
    Event::sign(secret, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASKER: [u8; 32] = [
        0x4e, 0xa7, 0xb8, 0xb4, 0x1c, 0x13, 0x64, 0xf3,
        0xc5, 0x6d, 0x5e, 0x62, 0xd2, 0x18, 0x0a, 0x62,
        0x29, 0x8c, 0xf3, 0xbb, 0xce, 0x40, 0xdc, 0xcd,
        0xb5, 0x6d, 0xa7, 0x01, 0xda, 0xaa, 0x56, 0x82,
    ];
    const SEEDER: [u8; 32] = [9; 32];

    #[test]
    fn each_side_signs_its_own_event() {
        let asker = ask(&SecretKey::from_slice(&ASKER).unwrap(), "ask");
        let seeder = ask(&SecretKey::from_slice(&SEEDER).unwrap(), "ask");
        assert_ne!(asker.pubkey, seeder.pubkey);
    }
}

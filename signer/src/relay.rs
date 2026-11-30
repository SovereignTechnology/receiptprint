use nostr::{Event, SecretKey};

/// Whether two events came from different signers.
pub fn differ(a: &Event, b: &Event) -> bool {
    a.pubkey != b.pubkey
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDER: [u8; 32] = [9; 32];

    fn key(n: u8) -> SecretKey {
        SecretKey::from_slice(&[n; 32]).unwrap()
    }

    #[test]
    fn two_signers_differ() {
        let seeder = SecretKey::from_slice(&SEEDER).unwrap();
        let viewer = key(41);
        assert!(differ(&Event::sign(&seeder, "a"), &Event::sign(&viewer, "a")));
        assert!(!differ(&Event::sign(&viewer, "a"), &Event::sign(&viewer, "b")));
    }
}

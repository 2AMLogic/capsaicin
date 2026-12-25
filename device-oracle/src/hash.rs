//! SHA-256 for cache keys and PDK fingerprints, over the `sha2` crate. This
//! crate is the workspace's only direct `sha2` dependency: `capsaicin-corpus`
//! hashes through this module, and `capsaicin-profile` through
//! `capsaicin_corpus::digest`.

use sha2::Digest;

/// Incremental SHA-256.
#[derive(Clone, Debug, Default)]
pub struct Sha256(sha2::Sha256);

impl Sha256 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    pub fn finish(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

/// SHA-256 of `data` as a lowercase hex string.
pub fn hex_digest(data: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(data);
    to_hex(&hash.finish())
}

pub fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_answers() {
        assert_eq!(
            hex_digest(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex_digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex_digest(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn chunking_does_not_change_the_digest() {
        let data: Vec<u8> = (0..1000u32).map(|i| (i * 7 % 251) as u8).collect();
        let whole = hex_digest(&data);
        for chunk in [1usize, 3, 7, 63, 64, 65, 127, 333] {
            let mut hash = Sha256::new();
            for piece in data.chunks(chunk) {
                hash.update(piece);
            }
            assert_eq!(to_hex(&hash.finish()), whole, "chunk size {chunk}");
        }
    }
}

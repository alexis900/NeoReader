//! Pure Rust WPA/WPA2 PSK derivation (PBKDF2-HMAC-SHA1, 4096 rounds).
//!
//! Computing the PSK in-process avoids passing Wi-Fi passphrases as command
//! line arguments to an external helper such as `wpa_passphrase`, where other
//! processes could read them from `/proc/<pid>/cmdline`.

fn sha1_block(data: &[u8]) -> [u8; 20] {
    let mut h = [
        0x6745_2301u32,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn hmac_sha1(key: &[u8], data: &[u8]) -> [u8; 20] {
    let mut normalized = [0u8; 64];
    if key.len() > 64 {
        normalized[..20].copy_from_slice(&sha1_block(key));
    } else {
        normalized[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + data.len());
    let mut outer = Vec::with_capacity(84);
    for &byte in &normalized {
        inner.push(byte ^ 0x36);
        outer.push(byte ^ 0x5c);
    }
    inner.extend_from_slice(data);
    let inner_hash = sha1_block(&inner);
    outer.extend_from_slice(&inner_hash);
    sha1_block(&outer)
}

fn pbkdf2_hmac_sha1(password: &[u8], salt: &[u8], iterations: u32, out_len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(out_len);
    let mut block = 1u32;
    while out.len() < out_len {
        let mut salt_block = Vec::with_capacity(salt.len() + 4);
        salt_block.extend_from_slice(salt);
        salt_block.extend_from_slice(&block.to_be_bytes());
        let mut u = hmac_sha1(password, &salt_block);
        let mut t = u;
        for _ in 1..iterations {
            u = hmac_sha1(password, &u);
            for (t_byte, u_byte) in t.iter_mut().zip(u.iter()) {
                *t_byte ^= *u_byte;
            }
        }
        let take = (out_len - out.len()).min(20);
        out.extend_from_slice(&t[..take]);
        block = block.wrapping_add(1);
    }
    out
}

pub(crate) fn wpa_psk(ssid: &str, password: &str) -> Result<String, String> {
    let password = password.trim();
    if password.len() == 64 && password.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Ok(password.to_ascii_lowercase());
    }
    let bytes = password.as_bytes();
    if !(8..=63).contains(&bytes.len()) {
        return Err("Wi-Fi passphrase must be 8..63 characters".into());
    }
    if bytes.iter().any(|&byte| byte < 0x20 || byte == 0x7f) {
        return Err("Wi-Fi passphrase contains a control character".into());
    }
    let psk = pbkdf2_hmac_sha1(bytes, ssid.as_bytes(), 4096, 32);
    let mut out = String::with_capacity(64);
    for byte in psk {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_ieee_802_11_test_vector() {
        assert_eq!(
            wpa_psk("IEEE", "password").unwrap(),
            "f42c6fc52df0ebef9ebb4b90b38a5f902e83fe1b135a70e23aed762e9710a12e"
        );
    }

    #[test]
    fn accepts_explicit_64_hex_psk_and_normalizes_case() {
        let psk = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF";
        assert_eq!(wpa_psk("Red", psk).unwrap(), psk.to_ascii_lowercase());
    }

    #[test]
    fn rejects_short_or_control_character_passphrases() {
        assert!(wpa_psk("Red", "short").is_err());
        assert!(wpa_psk("Red", "1234567\u{0001}").is_err());
        assert!(wpa_psk("Red", &"z".repeat(64)).is_err());
    }
}

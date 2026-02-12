fn get_delta() -> u32 {
    let a = (0x50u32 + 0x4E) << 24;
    let b = (0x20u32 + 0x17) << 16; // 0x37
    let c = (0x70u32 + 0x09) << 8; // 0x79
    let d = 0x60u32 + 0x59; // 0xB9

    let z = (a ^ a) | (b & !b);
    (a | b | c | d) ^ z
}

#[inline(always)]
fn to_bytes(v: &[u32], include_length: bool) -> Vec<u8> {
    let length: u32 = v.len() as u32;

    let mut n: u32 = length << 2;

    if include_length {
        let m: u32 = v[length as usize - 1];
        n -= 4;
        assert!(!((m < n - 3) || (m > n)));
        n = m;
    }

    let mut bytes: Vec<u8> = vec![0; n as usize];

    for i in 0..n {
        bytes[i as usize] = (v[(i >> 2) as usize] >> ((i & 3) << 3)) as u8;
    }

    bytes
}

#[inline(always)]
pub fn to_u32(s: &[u8], include_length: bool) -> Vec<u32> {
    let length: u32 = s.len() as u32;

    let mut n: u32 = length >> 2;

    if length & 3 != 0 {
        n += 1;
    }

    let mut v;

    if include_length {
        v = vec![0; n as usize + 1];
        v[n as usize] = length;
    } else {
        v = vec![0; n as usize];
    }

    for i in 0..length {
        v[(i >> 2) as usize] |= (s[i as usize] as u32) << ((i & 3) << 3);
    }

    v
}

#[inline(always)]
fn mx(sum: u32, y: u32, z: u32, p: u32, e: u32, k: &[u32]) -> u32 {
    ((z >> 5 ^ y << 2).wrapping_add(y >> 3 ^ z << 4))
        ^ ((sum ^ y).wrapping_add(k[(p & 3 ^ e) as usize] ^ z))
}

#[inline(always)]
fn pad_key(key: &[u8]) -> [u32; 4] {
    let mut key_padded = [0u8; 16];
    let key_len = key.len().min(16);
    key_padded[..key_len].copy_from_slice(&key[..key_len]);
    [
        u32::from_le_bytes([key_padded[0], key_padded[1], key_padded[2], key_padded[3]]),
        u32::from_le_bytes([key_padded[4], key_padded[5], key_padded[6], key_padded[7]]),
        u32::from_le_bytes([key_padded[8], key_padded[9], key_padded[10], key_padded[11]]),
        u32::from_le_bytes([
            key_padded[12],
            key_padded[13],
            key_padded[14],
            key_padded[15],
        ]),
    ]
}

/// XXTEA encrypt function
pub fn _encrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    let delta = get_delta();
    let mut v = to_u32(data, true);

    // Pad key to 16 bytes
    let k = pad_key(key);

    let length = v.len();
    let n = length - 1;
    if n < 1 {
        return to_bytes(&v, false);
    }

    let mut z = v[n];
    let mut sum: u32 = 0;
    let mut q = 6 + 52 / (n + 1);

    while q > 0 {
        sum = sum.wrapping_add(delta);
        let e = (sum >> 2) & 3;

        for p in 0..n {
            let y = v[p + 1];
            v[p] = v[p].wrapping_add(mx(sum, y, z, p as u32, e, &k));
            z = v[p];
        }

        let y = v[0];
        v[n] = v[n].wrapping_add(mx(sum, y, z, n as u32, e, &k));
        z = v[n];

        q -= 1;
    }

    to_bytes(&v, false)
}

// XXTEA decrypt use u128 key
pub fn decrypt_u128_key(data: &[u8], key: u128) -> Vec<u8> {
    let key_bytes = key.to_le_bytes();
    decrypt(data, &key_bytes)
}

/// XXTEA decrypt function
pub fn decrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    let delta = get_delta();
    let mut v = to_u32(data, false);

    // Pad key to 16 bytes
    let k = pad_key(key);

    let n = v.len() - 1;
    if n < 1 {
        return to_bytes(&v, true);
    }

    let mut y = v[0];
    let q = 6 + 52 / (n + 1);
    let mut sum: u32 = (q as u32).wrapping_mul(delta);

    while sum != 0 {
        let e = (sum >> 2) & 3;

        for p in (1..=n).rev() {
            let z = v[p - 1];
            v[p] = v[p].wrapping_sub(mx(sum, y, z, p as u32, e, &k));
            y = v[p];
        }

        let z = v[n];
        v[0] = v[0].wrapping_sub(mx(sum, y, z, 0, e, &k));
        y = v[0];

        sum = sum.wrapping_sub(delta);
    }

    to_bytes(&v, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let key = b"1234567890123456";
        let data = b"Hello, XXTEA!";

        let encrypted = _encrypt(data, key);
        let decrypted = decrypt(&encrypted, key);

        assert_eq!(decrypted, data);
    }

    #[test]
    fn test_encrypt_decrypt_short_key() {
        let key = b"short";
        let data = b"Test data with short key";

        let encrypted = _encrypt(data, key);
        let decrypted = decrypt(&encrypted, key);

        assert_eq!(decrypted, data);
    }

    #[test]
    fn test_encrypt_decrypt_empty() {
        let key = b"testkey";
        let data = b"";

        let encrypted = _encrypt(data, key);
        let decrypted = decrypt(&encrypted, key);

        assert_eq!(decrypted, data);
    }
}

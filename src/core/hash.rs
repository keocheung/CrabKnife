use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};

pub const HASHING_CANCELED: &str = "Hashing canceled.";
const HASH_CHUNK_SIZE: usize = 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HashAlgorithm {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
    Blake3,
    Crc32,
}

impl HashAlgorithm {
    pub const ALL: [Self; 7] = [
        Self::Md5,
        Self::Sha1,
        Self::Sha256,
        Self::Sha384,
        Self::Sha512,
        Self::Blake3,
        Self::Crc32,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Md5 => "MD5",
            Self::Sha1 => "SHA-1",
            Self::Sha256 => "SHA-256",
            Self::Sha384 => "SHA-384",
            Self::Sha512 => "SHA-512",
            Self::Blake3 => "BLAKE3",
            Self::Crc32 => "CRC32",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HashProgress {
    pub processed_bytes: u64,
    pub total_bytes: u64,
}

impl HashProgress {
    pub fn fraction(self) -> f32 {
        if self.total_bytes == 0 {
            1.0
        } else {
            (self.processed_bytes as f64 / self.total_bytes as f64).clamp(0.0, 1.0) as f32
        }
    }
}

pub fn hash_bytes(algorithm: HashAlgorithm, bytes: &[u8]) -> String {
    match algorithm {
        HashAlgorithm::Md5 => digest_to_hex(Md5::digest(bytes)),
        HashAlgorithm::Sha1 => digest_to_hex(Sha1::digest(bytes)),
        HashAlgorithm::Sha256 => digest_to_hex(Sha256::digest(bytes)),
        HashAlgorithm::Sha384 => digest_to_hex(Sha384::digest(bytes)),
        HashAlgorithm::Sha512 => digest_to_hex(Sha512::digest(bytes)),
        HashAlgorithm::Blake3 => blake3::hash(bytes).to_hex().to_string(),
        HashAlgorithm::Crc32 => format!("{:08x}", crc32fast::hash(bytes)),
    }
}

pub fn hash_file(
    path: &Path,
    algorithm: HashAlgorithm,
    cancel_flag: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(HashProgress),
) -> Result<String, String> {
    let file = File::open(path).map_err(|error| format!("Could not read file: {error}"))?;
    let total_bytes = file.metadata().map(|metadata| metadata.len()).unwrap_or(0);
    let mut reader = BufReader::new(file);
    let mut hasher = StreamingHasher::new(algorithm);
    let mut processed_bytes = 0_u64;
    let mut buffer = vec![0_u8; HASH_CHUNK_SIZE];

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(HASHING_CANCELED.to_owned());
        }

        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("Could not read file: {error}"))?;
        if read == 0 {
            break;
        }

        hasher.update_native_file_chunk(&buffer[..read]);
        processed_bytes += read as u64;
        on_progress(HashProgress {
            processed_bytes,
            total_bytes,
        });
    }

    Ok(hasher.finalize())
}

pub enum StreamingHasher {
    Md5(Md5),
    Sha1(Sha1),
    Sha256(Sha256),
    Sha384(Sha384),
    Sha512(Sha512),
    Blake3(blake3::Hasher),
    Crc32(crc32fast::Hasher),
}

impl StreamingHasher {
    pub fn new(algorithm: HashAlgorithm) -> Self {
        match algorithm {
            HashAlgorithm::Md5 => Self::Md5(Md5::new()),
            HashAlgorithm::Sha1 => Self::Sha1(Sha1::new()),
            HashAlgorithm::Sha256 => Self::Sha256(Sha256::new()),
            HashAlgorithm::Sha384 => Self::Sha384(Sha384::new()),
            HashAlgorithm::Sha512 => Self::Sha512(Sha512::new()),
            HashAlgorithm::Blake3 => Self::Blake3(blake3::Hasher::new()),
            HashAlgorithm::Crc32 => Self::Crc32(crc32fast::Hasher::new()),
        }
    }

    pub fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Md5(hasher) => hasher.update(bytes),
            Self::Sha1(hasher) => hasher.update(bytes),
            Self::Sha256(hasher) => hasher.update(bytes),
            Self::Sha384(hasher) => hasher.update(bytes),
            Self::Sha512(hasher) => hasher.update(bytes),
            Self::Blake3(hasher) => {
                hasher.update(bytes);
            }
            Self::Crc32(hasher) => hasher.update(bytes),
        }
    }

    pub fn update_native_file_chunk(&mut self, bytes: &[u8]) {
        match self {
            Self::Blake3(hasher) => {
                hasher.update_rayon(bytes);
            }
            _ => self.update(bytes),
        }
    }

    pub fn finalize(self) -> String {
        match self {
            Self::Md5(hasher) => digest_to_hex(hasher.finalize()),
            Self::Sha1(hasher) => digest_to_hex(hasher.finalize()),
            Self::Sha256(hasher) => digest_to_hex(hasher.finalize()),
            Self::Sha384(hasher) => digest_to_hex(hasher.finalize()),
            Self::Sha512(hasher) => digest_to_hex(hasher.finalize()),
            Self::Blake3(hasher) => hasher.finalize().to_hex().to_string(),
            Self::Crc32(hasher) => format!("{:08x}", hasher.finalize()),
        }
    }
}

fn digest_to_hex(digest: impl AsRef<[u8]>) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let bytes = digest.as_ref();
    let mut output = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }

    output
}

pub fn format_byte_count(byte_count: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut value = byte_count as f64;
    let mut unit_index = 0;

    while value >= 1024.0 && unit_index < UNITS.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{byte_count} B")
    } else if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit_index])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit_index])
    } else {
        format!("{value:.2} {}", UNITS[unit_index])
    }
}

pub fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs_f64();

    if seconds < 0.001 {
        format!("{:.0} us", seconds * 1_000_000.0)
    } else if seconds < 1.0 {
        format!("{:.1} ms", seconds * 1_000.0)
    } else if seconds < 10.0 {
        format!("{seconds:.2} s")
    } else {
        format!("{seconds:.1} s")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareResult {
    Empty,
    Match,
    Mismatch,
}

pub fn compare_hashes(output_text: &str, compare_text: &str) -> CompareResult {
    let normalized_compare = normalize_hash(compare_text);
    if normalized_compare.is_empty() {
        return CompareResult::Empty;
    }

    if normalize_hash(output_text) == normalized_compare {
        CompareResult::Match
    } else {
        CompareResult::Mismatch
    }
}

fn normalize_hash(hash: &str) -> String {
    hash.chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_with_md5() {
        assert_eq!(
            hash_bytes(HashAlgorithm::Md5, b"abc"),
            "900150983cd24fb0d6963f7d28e17f72"
        );
    }

    #[test]
    fn hashes_with_sha1() {
        assert_eq!(
            hash_bytes(HashAlgorithm::Sha1, b"abc"),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
    }

    #[test]
    fn hashes_and_streams_md5_and_sha_across_block_boundaries() {
        let bytes = vec![b'a'; 1_000_000];
        let cases = [
            (HashAlgorithm::Md5, "7707d6ae4e027c70eea2a935c2296f21"),
            (
                HashAlgorithm::Sha1,
                "34aa973cd4c4daa4f61eeb2bdbad27316534016f",
            ),
            (
                HashAlgorithm::Sha256,
                "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
            ),
            (
                HashAlgorithm::Sha384,
                "9d0e1809716474cb086e834e310a4a1ced149e9c00f248527972cec5704c2a5b07b8b3dc38ecc4ebae97ddd87f3d8985",
            ),
            (
                HashAlgorithm::Sha512,
                "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b",
            ),
        ];
        for (algorithm, expected) in cases {
            assert_eq!(hash_bytes(algorithm, &bytes), expected);
            let mut hasher = StreamingHasher::new(algorithm);
            for chunk in bytes.chunks(127) {
                hasher.update(chunk);
            }
            assert_eq!(hasher.finalize(), expected);
        }
    }

    #[test]
    fn hashes_with_sha256() {
        assert_eq!(
            hash_bytes(HashAlgorithm::Sha256, b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hashes_with_crc32() {
        assert_eq!(hash_bytes(HashAlgorithm::Crc32, b"abc"), "352441c2");
    }

    #[test]
    fn formats_byte_counts_for_display() {
        assert_eq!(format_byte_count(512), "512 B");
        assert_eq!(format_byte_count(1024), "1.00 KiB");
        assert_eq!(format_byte_count(10 * 1024 * 1024), "10.0 MiB");
        assert_eq!(format_byte_count(1024 * 1024 * 1024), "1.00 GiB");
    }

    #[test]
    fn formats_durations_for_display() {
        assert_eq!(format_duration(Duration::from_micros(500)), "500 us");
        assert_eq!(format_duration(Duration::from_millis(25)), "25.0 ms");
        assert_eq!(format_duration(Duration::from_millis(1500)), "1.50 s");
        assert_eq!(format_duration(Duration::from_secs(12)), "12.0 s");
    }

    #[test]
    fn compares_hashes_without_case_or_whitespace_sensitivity() {
        assert_eq!(
            compare_hashes(
                "900150983cd24fb0d6963f7d28e17f72",
                "90015098 3CD24FB0D6963F7D28E17F72"
            ),
            CompareResult::Match
        );
    }

    #[test]
    fn reports_empty_compare_text() {
        assert_eq!(
            compare_hashes("900150983cd24fb0d6963f7d28e17f72", " \n\t"),
            CompareResult::Empty
        );
    }
}

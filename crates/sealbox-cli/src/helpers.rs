use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sealbox_core::{
    Result, SealBoxError,
    archive::{CompressionMethod, parse_code_page},
    encoding::CodepageId,
    hash::HashAlgorithm,
    par2::Par2VolumeScheme,
    recovery::RuleTransform,
    security::sanitize_archive_path,
    sevenzip::SevenZipEngine,
    task::ShellDialect,
};

pub(crate) fn load_engine(explicit: Option<&Path>) -> Result<SevenZipEngine> {
    match explicit {
        Some(p) => SevenZipEngine::load(p),
        None => SevenZipEngine::load_auto(),
    }
}

pub(crate) fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub(crate) fn parse_compression_method(raw: &str) -> CompressionMethod {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "default" => CompressionMethod::Default,
        "store" | "copy" => CompressionMethod::Store,
        "lzma2" => CompressionMethod::Lzma2,
        "flzma2" | "fast-lzma2" => CompressionMethod::FastLzma2,
        "deflate" => CompressionMethod::Deflate,
        "zstd" | "zst" => CompressionMethod::Zstd,
        "brotli" | "br" => CompressionMethod::Brotli,
        "lz4" => CompressionMethod::Lz4,
        "lz5" => CompressionMethod::Lz5,
        "lizard" => CompressionMethod::Lizard,
        other => CompressionMethod::Custom(other.to_string()),
    }
}

pub(crate) fn parse_codepage(raw: &str) -> Result<CodepageId> {
    CodepageId::from_name(raw).ok_or_else(|| {
        SealBoxError::UnsupportedFormat(format!(
            "unknown codepage '{raw}' (expected: auto, utf8, gbk, big5, shift-jis, euc-kr, cp866, win1251, win1252)"
        ))
    })
}

pub(crate) fn parse_optional_native_code_page(raw: Option<&str>) -> Result<Option<u32>> {
    let Some(spec) = raw else {
        return Ok(None);
    };
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") || trimmed == "0" {
        return Ok(None);
    }
    parse_code_page(trimmed).map(Some).ok_or_else(|| {
        SealBoxError::UnsupportedFormat(format!(
            "unknown code page '{spec}' (expected: auto, utf8, gbk, big5, shift-jis, euc-kr, or numeric Windows code page like 936/932)"
        ))
    })
}

pub(crate) fn parse_zip_encryption(raw: &str) -> Result<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "aes256" | "aes-256" => Ok("AES256".to_string()),
        "zipcrypto" | "zip-crypto" | "legacy" => Ok("ZipCrypto".to_string()),
        _ => Err(SealBoxError::UnsupportedFormat(format!(
            "invalid --zip-encryption '{raw}' (expected: AES256 or ZipCrypto)"
        ))),
    }
}

pub(crate) fn parse_rename_spec(raw: &str) -> Result<(u32, String)> {
    let Some((idx_str, new_path_raw)) = raw.split_once('=') else {
        return Err(SealBoxError::UnsupportedFormat(format!(
            "invalid --rename '{raw}' (expected IDX=NEW_PATH)"
        )));
    };
    let idx = idx_str.trim().parse::<u32>().map_err(|_| {
        SealBoxError::UnsupportedFormat(format!(
            "invalid entry index '{}' in --rename '{raw}'",
            idx_str.trim()
        ))
    })?;
    let trimmed_path = new_path_raw.trim();
    let safe_path = sanitize_archive_path(trimmed_path)?;
    let normalized = safe_path.to_string_lossy().replace('\\', "/");
    Ok((idx, normalized))
}

pub(crate) fn parse_hash_algorithms(raw: &str) -> Result<Vec<HashAlgorithm>> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("all") {
        return Ok(HashAlgorithm::all().to_vec());
    }

    let mut algos = Vec::new();
    for part in trimmed.split(',') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        if token.eq_ignore_ascii_case("all") {
            return Ok(HashAlgorithm::all().to_vec());
        }
        let algo = HashAlgorithm::from_name(token).ok_or_else(|| {
            SealBoxError::UnsupportedFormat(format!(
                "unknown hash algorithm '{token}' (expected: crc32, crc64, md5, sha1, sha256, sha512, blake2b256, blake2b512, blake3, all)"
            ))
        })?;
        if !algos.contains(&algo) {
            algos.push(algo);
        }
    }

    if algos.is_empty() {
        return Err(SealBoxError::UnsupportedFormat(
            "no hash algorithm specified".into(),
        ));
    }

    Ok(algos)
}

pub(crate) fn parse_par2_volume_scheme(raw: &str) -> Result<Par2VolumeScheme> {
    let trimmed = raw.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "" | "exponential" | "exp" => Ok(Par2VolumeScheme::ExponentialVolumes),
        "single" | "one" => Ok(Par2VolumeScheme::SingleVolume),
        _ => {
            if let Some(count_str) = trimmed.strip_prefix("uniform:") {
                let blocks = count_str.parse::<u32>().map_err(|_| {
                    SealBoxError::UnsupportedFormat(format!(
                        "invalid uniform volume block count '{count_str}' in '{raw}'"
                    ))
                })?;
                if blocks == 0 {
                    return Err(SealBoxError::UnsupportedFormat(
                        "uniform PAR2 blocks_per_volume must be >= 1".into(),
                    ));
                }
                Ok(Par2VolumeScheme::UniformVolumes {
                    blocks_per_volume: blocks,
                })
            } else {
                Err(SealBoxError::UnsupportedFormat(format!(
                    "unknown PAR2 volume scheme '{raw}' (expected: exponential, single, or uniform:<N>)"
                )))
            }
        }
    }
}

pub(crate) fn parse_recovery_rules(raw: Option<&str>) -> Result<Vec<RuleTransform>> {
    let Some(spec) = raw else {
        return Ok(vec![RuleTransform::AsIs]);
    };
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return Ok(vec![
            RuleTransform::AsIs,
            RuleTransform::Lowercase,
            RuleTransform::Uppercase,
            RuleTransform::Capitalize,
            RuleTransform::Reverse,
            RuleTransform::LeetSpeak,
        ]);
    }

    let mut rules = Vec::new();
    for part in trimmed.split(',') {
        let token = part.trim().to_ascii_lowercase();
        if token.is_empty() {
            continue;
        }
        let rule = match token.as_str() {
            "asis" | "as-is" | "raw" | "identity" => RuleTransform::AsIs,
            "lower" | "lowercase" => RuleTransform::Lowercase,
            "upper" | "uppercase" => RuleTransform::Uppercase,
            "cap" | "capitalize" | "title" => RuleTransform::Capitalize,
            "rev" | "reverse" => RuleTransform::Reverse,
            "leet" | "leetspeak" | "l33t" => RuleTransform::LeetSpeak,
            other => {
                return Err(SealBoxError::UnsupportedFormat(format!(
                    "unknown recovery rule '{other}' (expected: all, asis, lower, upper, cap, rev, leet)"
                )));
            }
        };
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }

    if rules.is_empty() {
        return Err(SealBoxError::UnsupportedFormat(
            "recovery --rules list cannot be empty".into(),
        ));
    }

    Ok(rules)
}

pub(crate) fn parse_shell_dialect(raw: &str) -> Result<ShellDialect> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "powershell" | "ps" | "ps1" | "pwsh" => Ok(ShellDialect::PowerShell),
        "bash" | "sh" | "posix" | "posix-sh" | "zsh" => Ok(ShellDialect::PosixSh),
        _ => Err(SealBoxError::UnsupportedFormat(format!(
            "unknown shell dialect '{raw}' (expected: powershell or bash)"
        ))),
    }
}

pub(crate) fn derive_manifest_rel_path(file: &Path, manifest_dir: &Path) -> String {
    if let Ok(stripped) = file.strip_prefix(manifest_dir) {
        let s = stripped.to_string_lossy().replace('\\', "/");
        if sanitize_archive_path(&s).is_ok() {
            return s;
        }
    }

    if let Some(s) = fs::canonicalize(file)
        .ok()
        .zip(fs::canonicalize(manifest_dir).ok())
        .and_then(|(canon_file, canon_dir)| {
            canon_file
                .strip_prefix(&canon_dir)
                .ok()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
        })
        .filter(|s| sanitize_archive_path(s).is_ok())
    {
        return s;
    }

    let raw = file.to_string_lossy().replace('\\', "/");
    if sanitize_archive_path(&raw).is_ok() {
        return raw;
    }

    file.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or(raw)
}

pub(crate) fn default_par2_index_path(first_input: &Path) -> PathBuf {
    let mut os = first_input.as_os_str().to_os_string();
    os.push(".par2");
    PathBuf::from(os)
}

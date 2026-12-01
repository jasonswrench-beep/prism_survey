//! What an offered update must be before Prism Survey downloads it (decision 88). Shared by the updater (`updates.rs`)
//! and by the release build's check of `previous.json` (`examples/check_previous_feed.rs`), so both apply one rule.
//!
//! The feed (`latest.json`, `previous.json`) is not signed; only the setup file is. So a feed could pair an older,
//! genuinely signed setup file with a newer version number, or point at a file somewhere else. An offer is accepted only
//! when:
//!
//! * its address is exactly the setup file of that version on the project's release page (`download_url`), and
//! * its signature's trusted comment, which the signature covers, names exactly the setup file of that version
//!   (`setup_name`).
//!
//! Reading the comment here does not prove it genuine; the signature check of the download does (minisign's global
//! signature covers the comment, so an edited comment fails it). Whether the version is newer or older than the running
//! program is the caller's rule.

use base64::Engine as _;

/// Every setup file is downloaded from under this address, in a folder named after its release tag.
pub const DOWNLOADS: &str = "https://github.com/jasonswrench-beep/prism_survey/releases/download/";

/// The name Tauri's installer builder gives the setup file of a version, and so the name in its signature's trusted
/// comment (`file:`).
pub fn setup_name(version: &str) -> String {
    format!("Prism Survey_{version}_x64-setup.exe")
}

/// Where the setup file of a version is published: its release `v<version>`, under the name GitHub gives an attached
/// file (a space becomes a dot). `downloads` is `DOWNLOADS`, or a test server's address in the tests.
pub fn download_url(downloads: &str, version: &str) -> String {
    format!("{downloads}v{version}/{}", setup_name(version).replace(' ', "."))
}

fn decode(signature: &str) -> Result<minisign_verify::Signature, String> {
    let bad = || "the signature in the update feed is not valid".to_string();
    let bytes = base64::engine::general_purpose::STANDARD.decode(signature.trim()).map_err(|_| bad())?;
    let text = String::from_utf8(bytes).map_err(|_| bad())?;
    minisign_verify::Signature::decode(&text).map_err(|_| bad())
}

/// The `file:` value of a signature's trusted comment, given the text of a `.sig` file (base64 of a minisign signature).
pub fn signed_file_name(signature: &str) -> Result<String, String> {
    decode(signature)?
        .trusted_comment()
        .split('\t')
        .find_map(|field| field.strip_prefix("file:"))
        .map(str::to_string)
        .ok_or_else(|| "the signature in the update feed does not say which file it is for".to_string())
}

/// Whether an offer is the setup file of the version it announces, at its own address. Returns the version.
pub fn bound(version: &str, url: &str, signature: &str, downloads: &str) -> Result<semver::Version, String> {
    let parsed = semver::Version::parse(version)
        .map_err(|_| format!("the version in the update feed ({version}) is not a version number"))?;
    let expected = download_url(downloads, version);
    if url != expected {
        return Err(format!("the update feed points at {url}, not at the release page's file for version {version}"));
    }
    let signed = signed_file_name(signature)?;
    if signed != setup_name(version) {
        return Err(format!(
            "the file offered is not the one announced: its signature is for {signed}, but version {version} is {}",
            setup_name(version)
        ));
    }
    Ok(parsed)
}

/// Checks a file against a signature and a public key (both as the base64 text Tauri's signer writes). This also checks
/// the signature over the trusted comment. The program itself leaves this to the updater plugin, which checks every
/// download; the release build's check and the tests use it.
#[allow(dead_code)]
pub fn verify_file(pubkey: &str, bytes: &[u8], signature: &str) -> Result<(), String> {
    let text = base64::engine::general_purpose::STANDARD
        .decode(pubkey.trim())
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or("the update key is not valid")?;
    let key = minisign_verify::PublicKey::decode(&text).map_err(|e| format!("the update key is not valid ({e})"))?;
    key.verify(bytes, &decode(signature)?, false)
        .map_err(|e| format!("the file is not signed with the update key ({e})"))
}

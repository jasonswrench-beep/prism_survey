//! The release build's check of the outgoing feed before it becomes `previous.json` (decision 88). Run by
//! app\BUILD-INSTALLER.ps1 -Updates, in two steps:
//!
//!     cargo run --example check_previous_feed -- <feed.json> <new version>
//!         checks the feed's version (a version number, older than the one being built), its address (the release page's
//!         setup file of that version) and the file its signature names, then prints the address;
//!     cargo run --example check_previous_feed -- <feed.json> <new version> <setup file>
//!         checks all that again, and that the setup file downloaded from that address is signed with the update key
//!         built into the program (PUBKEY in src/updates.rs), which also proves the signature's comment genuine.
//!
//! Anything wrong ends it with a message and exit code 1, which stops the build. The same rules as the program's
//! (src/signed.rs), so a `previous.json` the build writes is one that Return to the previous version accepts.

#[path = "../src/signed.rs"]
mod signed;

const UPDATES_RS: &str = include_str!("../src/updates.rs");

fn check(feed: &str, new_version: &str, setup: Option<&[u8]>) -> Result<String, String> {
    let feed: serde_json::Value = serde_json::from_str(feed.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("the published latest.json is not valid JSON ({e})"))?;
    let version = feed["version"].as_str().ok_or("the published latest.json has no version")?;
    let entry = &feed["platforms"]["windows-x86_64"];
    let url = entry["url"].as_str().ok_or("the published latest.json has no address for Windows")?;
    let signature = entry["signature"].as_str().ok_or("the published latest.json has no signature for Windows")?;
    let offered = signed::bound(version, url, signature, signed::DOWNLOADS)?;
    let new = semver::Version::parse(new_version).map_err(|_| format!("{new_version} is not a version number"))?;
    if offered >= new {
        return Err(format!("the published latest.json is for version {offered}, which is not older than {new}"));
    }
    if let Some(bytes) = setup {
        let key = UPDATES_RS
            .lines()
            .find_map(|l| l.strip_prefix("pub const PUBKEY: &str = \"")?.strip_suffix("\";"))
            .ok_or("PUBKEY was not found in src/updates.rs")?;
        signed::verify_file(key, bytes, signature)?;
    }
    Ok(url.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (feed, version, setup) = match args.as_slice() {
        [feed, version] => (feed, version, None),
        [feed, version, setup] => (feed, version, Some(setup)),
        _ => {
            eprintln!("usage: check_previous_feed <feed.json> <new version> [<setup file>]");
            std::process::exit(2);
        }
    };
    let read = |p: &String| std::fs::read(p).map_err(|e| format!("{p}: {e}"));
    let result = read(feed).and_then(|text| {
        let bytes = setup.map(read).transpose()?;
        check(&String::from_utf8_lossy(&text), version, bytes.as_deref())
    });
    match result {
        Ok(url) => println!("{url}"),
        Err(why) => {
            eprintln!("The published update feed cannot become previous.json: {why}.");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUB: &str = include_str!("../tests/fixtures/update-test.pub");
    const SIGNATURE_OLD: &str = include_str!("../tests/fixtures/update-setup-old.bin.sig");
    const SETUP: &[u8] = include_bytes!("../tests/fixtures/update-setup.bin");

    fn feed(version: &str, url: &str, signature: &str) -> String {
        serde_json::json!({
            "version": version,
            "notes": "",
            "pub_date": "2026-11-15T12:00:00Z",
            "platforms": { "windows-x86_64": { "signature": signature.trim(), "url": url } },
        })
        .to_string()
    }

    fn right() -> String {
        signed::download_url(signed::DOWNLOADS, "0.0.1")
    }

    #[test]
    fn the_published_feed_of_an_older_release_passes_the_first_step() {
        assert_eq!(check(&feed("0.0.1", &right(), SIGNATURE_OLD), "0.3.1", None).unwrap(), right());
    }

    #[test]
    fn a_feed_that_is_not_older_or_not_bound_stops_the_build() {
        let not_older = check(&feed("0.0.1", &right(), SIGNATURE_OLD), "0.0.1", None).unwrap_err();
        assert!(not_older.contains("not older"), "{not_older}");
        let newer = signed::download_url(signed::DOWNLOADS, "9.9.9");
        assert!(check(&feed("9.9.9", &newer, SIGNATURE_OLD), "0.3.1", None).unwrap_err().contains("not the one announced"));
        for url in [
            right().replace("github.com", "example.org"),
            right().replace("/v0.0.1/", "/v0.0.2/"),
            right().replace("https://", "http://"),
            format!("{}#x", right()),
        ] {
            assert!(check(&feed("0.0.1", &url, SIGNATURE_OLD), "0.3.1", None).unwrap_err().contains("not at the release page"), "{url}");
        }
        assert!(check("not json", "0.3.1", None).is_err());
        assert!(check(&feed("one", &right(), SIGNATURE_OLD), "0.3.1", None).unwrap_err().contains("not a version number"));
    }

    #[test]
    fn the_setup_file_must_carry_the_signature() {
        // The test key is not the built-in one, so a genuine test signature is refused at the second step, as is a
        // changed file; the key check itself is signed::verify_file, tested here with the test key.
        assert!(signed::verify_file(PUB, SETUP, SIGNATURE_OLD).is_ok());
        let mut changed = SETUP.to_vec();
        changed[0] ^= 1;
        assert!(signed::verify_file(PUB, &changed, SIGNATURE_OLD).is_err());
        assert!(check(&feed("0.0.1", &right(), SIGNATURE_OLD), "0.3.1", Some(SETUP)).unwrap_err().contains("not signed with the update key"));
    }
}

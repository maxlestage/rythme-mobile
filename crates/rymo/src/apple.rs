//! TestFlight without a Mac of your own: everything Xcode would do, through
//! the App Store Connect API, with one key of it.
//!
//! - `rymo ios signing --store <folder>` registers the bundle id of the app,
//!   makes an Apple Distribution certificate and an App Store profile, and
//!   puts them in a keychain for `rymo build ios`. They are kept in
//!   `<folder>`, encrypted (AES-256-GCM, with a key made from the API key),
//!   and used again by the next builds, until they expire.
//! - `rymo ios upload` sends `dist/<app>.ipa` to App Store Connect, from
//!   where TestFlight installs it on the iPhone.
//!
//! The key: App Store Connect, Users and Access, Integrations, App Store
//! Connect API, a team key with the Admin access. Its id, its issuer id and
//! the `.p8` file are given by `APP_STORE_CONNECT_KEY_ID`,
//! `APP_STORE_CONNECT_ISSUER_ID` and `APP_STORE_CONNECT_KEY` (the text of
//! the `.p8`, or that text in base64).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::project::{Info, info};

const API: &str = "https://api.appstoreconnect.apple.com";

/// A key of the App Store Connect API.
pub struct Key {
    pub id: String,
    pub issuer: String,
    /// The `.p8`: a P-256 private key, PEM.
    pub pem: String,
}

impl Key {
    pub fn from_env() -> Result<Key, String> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        let (Some(id), Some(issuer), Some(key)) =
            (var("APP_STORE_CONNECT_KEY_ID"), var("APP_STORE_CONNECT_ISSUER_ID"), var("APP_STORE_CONNECT_KEY"))
        else {
            return Err("the App Store Connect API key is missing: APP_STORE_CONNECT_KEY_ID, APP_STORE_CONNECT_ISSUER_ID and APP_STORE_CONNECT_KEY (the text of the .p8)".into());
        };
        Ok(Key { id: id.trim().into(), issuer: issuer.trim().into(), pem: pem_of(&key)? })
    }

    /// A token of 20 minutes for the API (a JWT signed with ES256).
    pub fn token(&self, now: u64) -> Result<String, String> {
        let signing =
            SigningKey::from_pkcs8_pem(&self.pem).map_err(|_| "APP_STORE_CONNECT_KEY is not the .p8 of an App Store Connect key")?;
        let header = json!({"alg": "ES256", "kid": self.id, "typ": "JWT"});
        let claims = json!({"iss": self.issuer, "iat": now, "exp": now + 1200, "aud": "appstoreconnect-v1"});
        let message = format!("{}.{}", URL_SAFE_NO_PAD.encode(header.to_string()), URL_SAFE_NO_PAD.encode(claims.to_string()));
        let signature: Signature = signing.sign(message.as_bytes());
        Ok(format!("{message}.{}", URL_SAFE_NO_PAD.encode(signature.to_bytes())))
    }

    /// A request to the API: its answer, or Apple's explanation.
    fn api(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let token = self.token(now())?;
        let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
        let url = format!("{API}{path}");
        let auth = format!("Bearer {token}");
        let response = match (method, body) {
            ("GET", _) => agent.get(&url).header("Authorization", &auth).call(),
            (_, Some(body)) => agent.post(&url).header("Authorization", &auth).send_json(body),
            (_, None) => agent.post(&url).header("Authorization", &auth).send_empty(),
        };
        let mut response = response.map_err(|e| format!("App Store Connect could not be reached: {e}"))?;
        let status = response.status().as_u16();
        let text = response.body_mut().read_to_string().unwrap_or_default();
        let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if (200..300).contains(&status) {
            return Ok(value);
        }
        let details: Vec<String> = value["errors"]
            .as_array()
            .map(|errors| {
                errors.iter().map(|e| format!("{} {}", e["title"].as_str().unwrap_or(""), e["detail"].as_str().unwrap_or(""))).collect()
            })
            .unwrap_or_default();
        let hint = match status {
            401 => " (the key, its id or its issuer id is wrong)",
            403 => " (the key needs the Admin access)",
            _ => "",
        };
        Err(format!("App Store Connect answered {status}{hint}: {}", if details.is_empty() { text } else { details.join("; ") }))
    }

    /// The id of the bundle id in App Store Connect, registered if it is not yet.
    pub fn bundle_id(&self, identifier: &str, name: &str) -> Result<String, String> {
        let found = self.api("GET", &format!("/v1/bundleIds?filter%5Bidentifier%5D={identifier}&limit=200"), None)?;
        if let Some(item) = found["data"].as_array().into_iter().flatten().find(|b| b["attributes"]["identifier"] == identifier) {
            return Ok(item["id"].as_str().unwrap_or_default().to_string());
        }
        let name: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect();
        let name = if name.trim().is_empty() { "Rythme app".to_string() } else { name.trim().to_string() };
        println!("Registering the bundle id {identifier}…");
        let made = self.api(
            "POST",
            "/v1/bundleIds",
            Some(json!({"data": {"type": "bundleIds", "attributes": {"identifier": identifier, "name": name, "platform": "IOS"}}})),
        )?;
        Ok(made["data"]["id"].as_str().unwrap_or_default().to_string())
    }

    /// The numeric id of the app in App Store Connect, if it was made there.
    pub fn app(&self, identifier: &str) -> Result<Option<String>, String> {
        let found = self.api("GET", &format!("/v1/apps?filter%5BbundleId%5D={identifier}"), None)?;
        Ok(found["data"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["attributes"]["bundleId"] == identifier)
            .and_then(|a| a["id"].as_str())
            .map(String::from))
    }
}

/// The `.p8` given as its text, or as that text in base64.
pub fn pem_of(given: &str) -> Result<String, String> {
    let given = given.trim();
    if given.contains("-----BEGIN") {
        return Ok(given.replace("\\n", "\n").to_string());
    }
    let decoded = STANDARD
        .decode(given.split_whitespace().collect::<String>())
        .map_err(|_| "APP_STORE_CONNECT_KEY is neither a .p8 nor a .p8 in base64")?;
    String::from_utf8(decoded)
        .ok()
        .filter(|t| t.contains("-----BEGIN"))
        .ok_or_else(|| "APP_STORE_CONNECT_KEY is neither a .p8 nor a .p8 in base64".to_string())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The date of a day, `YYYY-MM-DD`, from days since 1970-01-01.
pub fn date(days: i64) -> String {
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}")
}

/// The key that encrypts the signing files: made from the API key, which is
/// secret already; nothing else to keep.
fn store_key(key: &Key) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rymo ios signing\n");
    hash.update(key.pem.trim().as_bytes());
    hash.finalize().into()
}

/// Encrypts with AES-256-GCM: `RYMO1`, the nonce, the ciphertext.
pub fn seal(secret: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = Aes256Gcm::new_from_slice(secret).map_err(|e| e.to_string())?;
    let mut nonce = [0u8; 12];
    getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
    let sealed = cipher.encrypt(&nonce.into(), plain).map_err(|_| "the signing files could not be encrypted")?;
    Ok([b"RYMO1".as_slice(), &nonce, &sealed].concat())
}

pub fn open(secret: &[u8; 32], sealed: &[u8]) -> Option<Vec<u8>> {
    let rest = sealed.strip_prefix(b"RYMO1")?;
    if rest.len() < 12 {
        return None;
    }
    let (nonce, body) = rest.split_at(12);
    let nonce: [u8; 12] = nonce.try_into().ok()?;
    Aes256Gcm::new_from_slice(secret).ok()?.decrypt(&nonce.into(), body).ok()
}

/// The signing files of an app, kept between builds.
fn stored(key: &Key, store: &Path, identifier: &str) -> Option<Value> {
    let sealed = std::fs::read(store.join(format!("{identifier}.signing"))).ok()?;
    let value: Value = serde_json::from_slice(&open(&store_key(key), &sealed)?).ok()?;
    // Made again a week before the certificate or the profile expires.
    let soon = date((now() / 86_400) as i64 + 7);
    let valid = |field: &str| value[field].as_str().is_some_and(|d| d.get(..10).is_some_and(|d| d > soon.as_str()));
    (value["bundle_id"] == identifier && valid("certificate_expires") && valid("profile_expires")).then_some(value)
}

fn run(command: &mut Command, what: &str) -> Result<(), String> {
    let out = command.output().map_err(|e| format!("{what} could not start: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("{what} failed: {}", String::from_utf8_lossy(&out.stderr).trim())) }
}

/// macOS's own openssl (LibreSSL): its .p12 files are the ones `security` imports.
fn openssl() -> Command {
    Command::new(if Path::new("/usr/bin/openssl").exists() { "/usr/bin/openssl" } else { "openssl" })
}

/// A new certificate and profile for the app, from Apple.
fn make(key: &Key, app: &Info, work: &Path) -> Result<Value, String> {
    let bundle = key.bundle_id(&app.id, &app.name)?;
    let private = work.join("key.pem");
    let csr = work.join("request.csr");
    run(openssl().args(["genrsa", "-out"]).arg(&private).arg("2048"), "openssl genrsa")?;
    run(
        openssl().args(["req", "-new", "-key"]).arg(&private).arg("-out").arg(&csr).args(["-subj", "/CN=Rythme Mobile/O=Rythme Mobile"]),
        "openssl req",
    )?;
    let request = std::fs::read_to_string(&csr).map_err(|e| e.to_string())?;
    println!("Making an Apple Distribution certificate…");
    let certificate = key
        .api("POST", "/v1/certificates", Some(json!({"data": {"type": "certificates", "attributes": {"certificateType": "DISTRIBUTION", "csrContent": request}}})))
        .map_err(|e| format!("{e}\n(an account has few distribution certificates: revoke an old one in Certificates, Identifiers & Profiles if the limit is reached)"))?;
    let certificate_id = certificate["data"]["id"].as_str().unwrap_or_default().to_string();
    let der =
        STANDARD.decode(certificate["data"]["attributes"]["certificateContent"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
    std::fs::write(work.join("certificate.der"), der).map_err(|e| e.to_string())?;
    run(
        openssl().args(["x509", "-inform", "DER", "-in"]).arg(work.join("certificate.der")).arg("-out").arg(work.join("certificate.pem")),
        "openssl x509",
    )?;
    let mut password = [0u8; 16];
    getrandom::fill(&mut password).map_err(|e| e.to_string())?;
    let password: String = password.iter().map(|b| format!("{b:02x}")).collect();
    run(
        openssl()
            .args(["pkcs12", "-export", "-inkey"])
            .arg(&private)
            .arg("-in")
            .arg(work.join("certificate.pem"))
            .arg("-out")
            .arg(work.join("signing.p12"))
            .arg("-passout")
            .arg(format!("pass:{password}")),
        "openssl pkcs12",
    )?;
    println!("Making an App Store profile…");
    let profile = key.api(
        "POST",
        "/v1/profiles",
        Some(json!({"data": {
            "type": "profiles",
            "attributes": {"name": format!("rymo {} {}", app.id, now()), "profileType": "IOS_APP_STORE"},
            "relationships": {
                "bundleId": {"data": {"type": "bundleIds", "id": bundle}},
                "certificates": {"data": [{"type": "certificates", "id": certificate_id}]}
            }
        }})),
    )?;
    let p12 = std::fs::read(work.join("signing.p12")).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&private);
    Ok(json!({
        "bundle_id": app.id,
        "p12": STANDARD.encode(p12),
        "p12_password": password,
        "profile": profile["data"]["attributes"]["profileContent"],
        "certificate_expires": certificate["data"]["attributes"]["expirationDate"],
        "profile_expires": profile["data"]["attributes"]["expirationDate"],
    }))
}

/// `rymo ios signing`: the certificate and the profile, kept or made, in a
/// keychain of their own; `RYMO_IOS_IDENTITY` and `RYMO_IOS_PROFILE` for
/// `rymo build ios` (in `$GITHUB_ENV` on GitHub).
pub fn signing(dir: &Path, store: &Path) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("the signing files are made and used on a Mac (GitHub's macOS runners are Macs)".into());
    }
    let key = Key::from_env()?;
    let app = app_info(dir)?;
    let work = dir.join(".rymo").join("ios").join("signing");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    // `security` reads a relative keychain as one of ~/Library/Keychains.
    let work = std::fs::canonicalize(&work).map_err(|e| e.to_string())?;
    let files = match stored(&key, store, &app.id) {
        Some(files) => {
            println!("✓ The certificate and the profile of {} are kept from a previous build", app.id);
            files
        }
        None => {
            let files = make(&key, &app, &work)?;
            std::fs::create_dir_all(store).map_err(|e| e.to_string())?;
            let sealed = seal(&store_key(&key), files.to_string().as_bytes())?;
            std::fs::write(store.join(format!("{}.signing", app.id)), sealed).map_err(|e| e.to_string())?;
            println!("✓ New certificate and profile, kept encrypted in {}", store.display());
            files
        }
    };
    let p12 = work.join("signing.p12");
    let profile = work.join("profile.mobileprovision");
    std::fs::write(&p12, STANDARD.decode(files["p12"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    std::fs::write(&profile, STANDARD.decode(files["profile"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let identity = keychain(&work, &p12, files["p12_password"].as_str().unwrap_or_default())?;
    if let Ok(env) = std::env::var("GITHUB_ENV") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().append(true).open(env).map_err(|e| e.to_string())?;
        writeln!(file, "RYMO_IOS_IDENTITY={identity}\nRYMO_IOS_PROFILE={}", profile.display()).map_err(|e| e.to_string())?;
    }
    println!("✓ Signing identity {identity}, profile {}", profile.display());
    Ok(())
}

/// A keychain of its own for the certificate, with Apple's intermediate
/// certificate: the signing identity (its SHA-1).
fn keychain(work: &Path, p12: &Path, password: &str) -> Result<String, String> {
    let chain = work.join("rymo.keychain-db");
    let mut secret = [0u8; 16];
    getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
    let secret: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    let security = |args: &[&str]| -> Result<String, String> {
        let out = Command::new("security").args(args).output().map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            Err(format!("security {} failed: {}", args[0], String::from_utf8_lossy(&out.stderr).trim()))
        }
    };
    let chain_s = chain.to_string_lossy().to_string();
    security(&["create-keychain", "-p", &secret, &chain_s])?;
    security(&["set-keychain-settings", "-lut", "21600", &chain_s])?;
    security(&["unlock-keychain", "-p", &secret, &chain_s])?;
    // Apple's intermediate certificate, for the chain of the signature.
    let wwdr = work.join("AppleWWDRCAG3.cer");
    if let Ok(mut response) = ureq::get("https://www.apple.com/certificateauthority/AppleWWDRCAG3.cer").call()
        && let Ok(bytes) = response.body_mut().read_to_vec()
        && std::fs::write(&wwdr, bytes).is_ok()
    {
        let _ = security(&["import", &wwdr.to_string_lossy(), "-k", &chain_s]);
    }
    security(&["import", &p12.to_string_lossy(), "-k", &chain_s, "-P", password, "-T", "/usr/bin/codesign", "-T", "/usr/bin/security"])?;
    security(&["set-key-partition-list", "-S", "apple-tool:,apple:,codesign:", "-s", "-k", &secret, &chain_s])?;
    let mut list: Vec<String> = security(&["list-keychains", "-d", "user"])?
        .lines()
        .map(|l| l.trim().trim_matches('"').to_string())
        .filter(|l| !l.is_empty())
        .collect();
    list.insert(0, chain_s.clone());
    let mut args = vec!["list-keychains", "-d", "user", "-s"];
    args.extend(list.iter().map(String::as_str));
    security(&args)?;
    let identities = security(&["find-identity", "-v", "-p", "codesigning", &chain_s])?;
    identities
        .lines()
        .find_map(|l| l.split_whitespace().nth(1).filter(|h| h.len() == 40).map(String::from))
        .ok_or_else(|| "the certificate is not a signing identity in the keychain".into())
}

fn app_info(dir: &Path) -> Result<Info, String> {
    let file = crate::app_file(dir)?;
    let source = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let dir = std::fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let folder = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    Ok(info(&source, &folder))
}

/// `rymo ios upload`: `dist/<app>.ipa` to App Store Connect, then TestFlight.
pub fn upload(dir: &Path) -> Result<(), String> {
    let key = Key::from_env()?;
    let app = app_info(dir)?;
    let ipa = dir.join("dist").join(format!("{}.ipa", app.slug));
    if !ipa.is_file() {
        return Err(format!("{} is not there: rymo build ios makes it", ipa.display()));
    }
    let Some(apple_id) = key.app(&app.id)? else {
        return Err(format!(
            "the app is not in App Store Connect yet. Make it once: App Store Connect, Apps, +, New App; platform iOS, the bundle id {}, any name and SKU. Then build again.",
            app.id
        ));
    };
    // altool reads the key from this folder.
    let keys = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".appstoreconnect").join("private_keys");
    std::fs::create_dir_all(&keys).map_err(|e| e.to_string())?;
    std::fs::write(keys.join(format!("AuthKey_{}.p8", key.id)), &key.pem).map_err(|e| e.to_string())?;
    let version = std::env::var("RYMO_VERSION").unwrap_or_else(|_| "1.0".into());
    let build = std::env::var("RYMO_BUILD").unwrap_or_else(|_| "1".into());
    println!("Sending {} {version} ({build}) to App Store Connect…", app.name);
    let status = Command::new("xcrun")
        .args(["altool", "--upload-package"])
        .arg(&ipa)
        .args(["--type", "ios", "--apple-id", &apple_id, "--bundle-id", &app.id])
        .args(["--bundle-version", &build, "--bundle-short-version-string", &version])
        .args(["--apiKey", &key.id, "--apiIssuer", &key.issuer])
        .status()
        .map_err(|e| format!("xcrun altool could not start: {e}"))?;
    if !status.success() {
        return Err("App Store Connect refused the app (its reasons are above)".into());
    }
    println!("✓ Sent. In a few minutes it is in TestFlight: open the TestFlight app on the iPhone.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::VerifyingKey;
    use p256::ecdsa::signature::Verifier;

    const P8: &str = "-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgKvBP9cgSiIePeMO+
ZfRc7LTmOORQpVK74/7KOpnXiIihRANCAARSIbD3TAi/yBBcODx+68XvOJqOt57V
8UTATLqjq5umBXYeGPyWCMA0y1nequ2odlCkHRQ1t4iPH/UyAjq0noas
-----END PRIVATE KEY-----";

    fn key() -> Key {
        Key { id: "ABC123DEFG".into(), issuer: "69a6de70-0000-47e3-e053-5b8c7c11a4d1".into(), pem: P8.into() }
    }

    #[test]
    fn the_token_is_a_jwt_signed_with_the_key() {
        let token = key().token(1_800_000_000).unwrap();
        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
        let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
        assert_eq!(header, json!({"alg": "ES256", "kid": "ABC123DEFG", "typ": "JWT"}));
        let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(claims["aud"], "appstoreconnect-v1");
        assert_eq!(claims["exp"].as_u64().unwrap() - claims["iat"].as_u64().unwrap(), 1200);
        let signature = Signature::from_slice(&URL_SAFE_NO_PAD.decode(parts[2]).unwrap()).unwrap();
        let verifying = VerifyingKey::from(&SigningKey::from_pkcs8_pem(P8).unwrap());
        assert!(verifying.verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature).is_ok());
    }

    #[test]
    fn the_p8_is_given_as_text_or_base64() {
        assert_eq!(pem_of(P8).unwrap(), P8);
        assert_eq!(pem_of(&STANDARD.encode(P8)).unwrap(), P8);
        assert!(pem_of("nonsense").is_err());
    }

    #[test]
    fn the_signing_files_are_encrypted_with_the_key() {
        let secret = store_key(&key());
        let sealed = seal(&secret, b"certificate").unwrap();
        assert!(!sealed.windows(11).any(|w| w == b"certificate"));
        assert_eq!(open(&secret, &sealed).unwrap(), b"certificate");
        let other = Key { pem: P8.replace("Kv", "Kw"), ..key() };
        assert!(open(&store_key(&other), &sealed).is_none(), "another key cannot read them");
    }

    #[test]
    fn kept_files_are_used_until_a_week_before_they_expire() {
        let store = std::env::temp_dir().join(format!("rymo-store-{}", std::process::id()));
        std::fs::create_dir_all(&store).unwrap();
        let k = key();
        let write = |expires: &str| {
            let v = json!({"bundle_id": "com.example.tempo", "certificate_expires": expires, "profile_expires": expires});
            std::fs::write(store.join("com.example.tempo.signing"), seal(&store_key(&k), v.to_string().as_bytes()).unwrap()).unwrap();
        };
        write("2999-01-01T00:00:00.000+0000");
        assert!(stored(&k, &store, "com.example.tempo").is_some());
        assert!(stored(&k, &store, "com.example.other").is_none());
        write(&format!("{}T00:00:00.000+0000", date((now() / 86_400) as i64 + 3)));
        assert!(stored(&k, &store, "com.example.tempo").is_none(), "made again before it expires");
        std::fs::remove_dir_all(store).unwrap();
    }

    #[test]
    fn days_become_dates() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(20_819), "2027-01-01");
        assert_eq!(date(19_782), "2024-02-29");
    }
}

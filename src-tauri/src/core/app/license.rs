use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Runtime};

const VERIFYING_KEY_BASE64: &str = "3DVUcEDLPDC0o7CuVPoEQErycMVpqNPkJTyj8cgrfv0=";
const SIGNING_CONTEXT: &str = "jan-galaxy-activation-v1:";
const ACTIVATION_PREFIX: &str = "GALAXY1";
const LICENSE_FILE: &str = "galaxy-license.json";

#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
struct LicenseFile {
    device_id: String,
    #[serde(default)]
    activation_code: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LicenseStatus {
    pub device_id: String,
    pub activated: bool,
}

fn license_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    crate::core::app::paths::app_data_dir_for(app)
        .map(|dir| dir.join(LICENSE_FILE))
        .map_err(|error| format!("Failed to resolve license storage: {error}"))
}

fn machine_bound_device_id() -> Result<String, String> {
    let machine_id = machine_uid::get()
        .map_err(|error| format!("Failed to resolve machine ID for Galaxy activation: {error}"))?;
    if machine_id.trim().is_empty() {
        return Err("Machine ID for Galaxy activation is empty".to_string());
    }

    let mut hasher = Sha256::new();
    hasher.update(b"jan-galaxy-device-v1:");
    hasher.update(machine_id.as_bytes());
    Ok(format!("{:x}", hasher.finalize()))
}

fn read_or_create_license(path: &Path, device_id: &str) -> Result<LicenseFile, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create license storage: {error}"))?;
    }

    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<LicenseFile>(&bytes)
            .map(|mut license| {
                license.device_id = device_id.to_string();
                license
            })
            .map_err(|error| format!("License storage is invalid: {error}")),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let license = LicenseFile {
                device_id: device_id.to_string(),
                activation_code: None,
            };
            let bytes = serde_json::to_vec_pretty(&license)
                .map_err(|error| format!("Failed to encode license storage: {error}"))?;
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
            {
                Ok(mut file) => {
                    use std::io::Write;
                    file.write_all(&bytes)
                        .map_err(|error| format!("Failed to persist device ID: {error}"))?;
                    Ok(license)
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => fs::read(path)
                    .map_err(|error| format!("Failed to read device ID: {error}"))
                    .and_then(|bytes| {
                        serde_json::from_slice::<LicenseFile>(&bytes)
                            .map(|mut license| {
                                license.device_id = device_id.to_string();
                                license
                            })
                            .map_err(|error| format!("License storage is invalid: {error}"))
                    }),
                Err(error) => Err(format!("Failed to persist device ID: {error}")),
            }
        }
        Err(error) => Err(format!("Failed to read license storage: {error}")),
    }
}

fn write_license(path: &Path, license: &LicenseFile) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(license)
        .map_err(|error| format!("Failed to encode license storage: {error}"))?;
    let temp_path = path.with_extension("json.tmp");
    fs::write(&temp_path, bytes)
        .map_err(|error| format!("Failed to write activation state: {error}"))?;
    if path.exists() {
        fs::remove_file(path)
            .map_err(|error| format!("Failed to replace activation state: {error}"))?;
    }
    fs::rename(&temp_path, path)
        .map_err(|error| format!("Failed to persist activation state: {error}"))
}

fn verifying_key_from_bytes(bytes: &[u8]) -> Result<VerifyingKey, String> {
    let key: [u8; 32] = bytes
        .try_into()
        .map_err(|_| "Activation verification key must be 32 bytes".to_string())?;
    VerifyingKey::from_bytes(&key).map_err(|error| format!("Invalid activation key: {error}"))
}

fn verify_activation_code_with_key(
    device_id: &str,
    code: &str,
    key: &VerifyingKey,
) -> Result<(), String> {
    let mut parts = code.trim().split('.');
    let prefix = parts.next();
    let encoded_device_id = parts.next();
    let encoded_signature = parts.next();
    if prefix != Some(ACTIVATION_PREFIX) || parts.next().is_some() {
        return Err("Activation code format is invalid".to_string());
    }

    let encoded_device_id =
        encoded_device_id.ok_or_else(|| "Activation code format is invalid".to_string())?;
    let code_device_id = URL_SAFE_NO_PAD
        .decode(encoded_device_id)
        .map_err(|_| "Activation code contains an invalid device ID".to_string())
        .and_then(|bytes| {
            String::from_utf8(bytes)
                .map_err(|_| "Activation code contains an invalid device ID".to_string())
        })?;
    if code_device_id != device_id {
        return Err("Activation code is for a different device".to_string());
    }

    let signature = encoded_signature
        .ok_or_else(|| "Activation code format is invalid".to_string())
        .and_then(|encoded| {
            URL_SAFE_NO_PAD
                .decode(encoded)
                .map_err(|_| "Activation code contains an invalid signature".to_string())
        })
        .and_then(|bytes| {
            Signature::from_slice(&bytes)
                .map_err(|_| "Activation code contains an invalid signature".to_string())
        })?;

    let message = format!("{SIGNING_CONTEXT}{device_id}");
    key.verify(message.as_bytes(), &signature)
        .map_err(|_| "Activation code signature is invalid".to_string())
}

fn verify_activation_code(device_id: &str, code: &str) -> Result<(), String> {
    let key_bytes = STANDARD
        .decode(VERIFYING_KEY_BASE64)
        .map_err(|error| format!("Invalid embedded activation key: {error}"))?;
    let key = verifying_key_from_bytes(&key_bytes)?;
    verify_activation_code_with_key(device_id, code, &key)
}

fn status_for(license: &LicenseFile) -> Result<LicenseStatus, String> {
    let activated = license
        .activation_code
        .as_ref()
        .map(|code| verify_activation_code(&license.device_id, code).is_ok())
        .unwrap_or(false);
    Ok(LicenseStatus {
        device_id: license.device_id.clone(),
        activated,
    })
}

pub fn is_activated<R: Runtime>(app: &AppHandle<R>) -> Result<bool, String> {
    let path = license_path(app)?;
    let device_id = machine_bound_device_id()?;
    let license = read_or_create_license(&path, &device_id)?;
    Ok(status_for(&license)?.activated)
}

pub fn require_activation<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    if is_activated(app)? {
        Ok(())
    } else {
        Err("Galaxy activation is required for this feature".to_string())
    }
}

#[tauri::command]
pub fn get_license_status<R: Runtime>(app: AppHandle<R>) -> Result<LicenseStatus, String> {
    let path = license_path(&app)?;
    let device_id = machine_bound_device_id()?;
    let license = read_or_create_license(&path, &device_id)?;
    status_for(&license)
}

#[tauri::command]
pub fn activate_license<R: Runtime>(
    app: AppHandle<R>,
    activation_code: String,
) -> Result<LicenseStatus, String> {
    let path = license_path(&app)?;
    let device_id = machine_bound_device_id()?;
    let mut license = read_or_create_license(&path, &device_id)?;
    verify_activation_code(&license.device_id, &activation_code)?;
    license.activation_code = Some(activation_code.trim().to_string());
    write_license(&path, &license)?;
    status_for(&license)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn signed_code(device_id: &str, key: &SigningKey) -> String {
        let message = format!("{SIGNING_CONTEXT}{device_id}");
        let signature = key.sign(message.as_bytes());
        format!(
            "{ACTIVATION_PREFIX}.{}.{}",
            URL_SAFE_NO_PAD.encode(device_id.as_bytes()),
            URL_SAFE_NO_PAD.encode(signature.to_bytes())
        )
    }

    #[test]
    fn accepts_a_valid_code_only_for_its_device() {
        let key = SigningKey::from_bytes(&[19; 32]);
        let code = signed_code("device-123", &key);

        assert!(verify_activation_code_with_key("device-123", &code, &key.verifying_key()).is_ok());
        assert!(
            verify_activation_code_with_key("different-device", &code, &key.verifying_key())
                .is_err()
        );
    }

    #[test]
    fn accepts_the_issuer_format_with_the_embedded_public_key() {
        let code = "GALAXY1.bGljZW5zZS10ZXN0LWRldmljZQ.hkKQYXsPudkbK54hde7ea4f81kUhajPGTCr0PdjGvQrjb-NZcNMF2FPqaBwoWNbyWIHfNT6ieDfl2dUQvUQ1BA";
        assert!(verify_activation_code("license-test-device", code).is_ok());
    }

    #[test]
    fn rejects_tampered_and_malformed_codes() {
        let key = SigningKey::from_bytes(&[19; 32]);
        let code = signed_code("device-123", &key);
        let tampered = format!("{code}x");

        assert!(
            verify_activation_code_with_key("device-123", &tampered, &key.verifying_key()).is_err()
        );
        assert!(verify_activation_code_with_key(
            "device-123",
            "GALAXY1.not-base64.signature",
            &key.verifying_key()
        )
        .is_err());
    }

    #[test]
    fn uses_the_machine_bound_device_id_instead_of_the_stored_value() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LICENSE_FILE);

        let first = read_or_create_license(&path, "machine-device-id").unwrap();
        let second = read_or_create_license(&path, "machine-device-id").unwrap();

        assert_eq!(first.device_id, second.device_id);
        assert_eq!(first.device_id, "machine-device-id");
        assert!(!status_for(&first).unwrap().activated);
    }

    #[test]
    fn copying_an_activation_and_editing_its_device_id_does_not_activate_another_machine() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LICENSE_FILE);
        let mut license = LicenseFile {
            device_id: "license-test-device".to_string(),
            activation_code: Some("GALAXY1.bGljZW5zZS10ZXN0LWRldmljZQ.hkKQYXsPudkbK54hde7ea4f81kUhajPGTCr0PdjGvQrjb-NZcNMF2FPqaBwoWNbyWIHfNT6ieDfl2dUQvUQ1BA".to_string()),
        };
        write_license(&path, &license).unwrap();

        assert!(
            status_for(&read_or_create_license(&path, "license-test-device").unwrap())
                .unwrap()
                .activated
        );

        license.device_id = "edited-device-id".to_string();
        write_license(&path, &license).unwrap();
        let copied = read_or_create_license(&path, "another-machine-id").unwrap();

        assert_eq!(copied.device_id, "another-machine-id");
        assert!(!status_for(&copied).unwrap().activated);
    }
}

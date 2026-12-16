use age::{
    Encryptor,
    pq::{Identity, Recipient},
    secrecy::SecretString,
};
use argon2::{Algorithm, Argon2, Params, PasswordHasher, Version};
use std::{
    io::{self, Read, Write},
    iter,
};

/// Generate a private key for encryption
pub fn generate_key() -> Identity {
    Identity::generate()
}

pub fn encryptor_from_passphrase(passphrase: &str) -> Encryptor {
    let passphrase = SecretString::from(passphrase.to_owned());
    age::Encryptor::with_user_passphrase(passphrase.clone())
}

/// Generate public key from the private key to decrypt
pub fn generate_pub_key(identity: &Identity) -> Recipient {
    identity.to_public()
}

/// Perform an encryption operation on the plaintext
pub fn encrypt(pubkey: &Recipient, plaintext: &str) -> Result<Vec<u8>, age::EncryptError> {
    Ok(age::encrypt(pubkey, plaintext.as_bytes())?)
}

/// Encrypt plaintext with a key generated from a passphrase
pub fn encrypt_from_passphrase(passphrase: &str, plaintext: &str) -> io::Result<Vec<u8>> {
    let encryptor = encryptor_from_passphrase(passphrase);
    let mut encrypted = vec![];
    let mut writer = encryptor.wrap_output(&mut encrypted)?;
    writer.write_all(plaintext.as_bytes())?;
    writer.finish()?;
    Ok(encrypted)
}

/// Decrypt ciphertext from a passphrase
pub fn decrypt_from_passphrase(
    passphrase: &str,
    ciphertext: &Vec<u8>,
) -> Result<Vec<u8>, age::DecryptError> {
    let passphrase = SecretString::from(passphrase);
    let decryptor = age::Decryptor::new(&ciphertext[..])?;
    let mut plaintext = vec![];
    let mut reader = decryptor.decrypt(iter::once(&age::scrypt::Identity::new(passphrase) as _))?;
    reader.read_to_end(&mut plaintext)?;
    Ok(plaintext)
}

/// Perform a decryption operation on the ciphertext
pub fn decrypt(key: &Identity, ciphertext: &Vec<u8>) -> Result<Vec<u8>, age::DecryptError> {
    Ok(age::decrypt(key, ciphertext)?)
}

// PASSWORD HASHING FOR LOGIN

/// Build an argon2 hasher with a pepper
pub fn build_argon2(pepper: &str) -> argon2::Result<Argon2<'_>> {
    Ok(Argon2::new_with_secret(
        pepper.as_bytes(),
        Algorithm::default(),
        Version::default(),
        Params::default(),
    )?)
}


pub fn hash_login_password(argon2: &Argon2, password: &str) -> argon2::password_hash::Result<String> {
    // let argon2 = 
    let password_hash = argon2.hash_password(password.as_bytes())?.to_string();
    Ok(password_hash.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        let test_plaintext = "Hello, World!";

        let key = generate_key();
        let pub_key = generate_pub_key(&key);

        let test_ciphertext = encrypt(&pub_key, test_plaintext).unwrap();

        // Make sure our ciphertext is not an empty string
        assert!(!test_ciphertext.is_empty());

        // Make sure the cipher text is different from our plaintext
        assert_ne!(test_plaintext.as_bytes(), test_ciphertext);
    }

    #[test]
    fn test_decrypt() {
        let test_plaintext = "Hello, World!";
        let key = generate_key();
        let pub_key = generate_pub_key(&key);
        let test_ciphertext = encrypt(&pub_key, test_plaintext).unwrap();
        let test_plaintext_decrypted = decrypt(&key, &test_ciphertext).unwrap();

        // Check that the strings match
        assert_eq!(
            String::from_utf8_lossy_owned(test_plaintext_decrypted.clone()),
            String::from(test_plaintext)
        );

        // Check that the string length matches
        assert!(test_plaintext_decrypted.len() == test_plaintext.len());
    }

    // Test both encrypt_from_passphrase() and decrypt_from_passprase()
    #[test]
    fn test_encrypt_and_decrypt_from_passphrase() {
        let test_plaintext = "Hello, World!";
        let passphrase = "beans123";
        let ciphertext = encrypt_from_passphrase(passphrase, test_plaintext).unwrap();

        // Check that the plaintext and ciphertext are different
        assert_ne!(test_plaintext.as_bytes(), ciphertext);

        // Make sure the cipher text isn't empty
        assert!(!ciphertext.is_empty());

        let plaintext = decrypt_from_passphrase(passphrase, &ciphertext).unwrap();

        // Make sure the decrypted plaintext matches the test plaintext
        assert_eq!(test_plaintext.as_bytes(), plaintext);

        // Make sure the length of the plainte
        assert!(plaintext.len() == test_plaintext.len());
    }

    #[test]
    fn test_build_argon2() {
        let test_argon2 = build_argon2("test pepper");
        assert!(test_argon2.is_ok());
    }

    #[test]
    fn test_hash_login_password() {
        let test_argon2 = build_argon2("test pepper").unwrap();
        let test_password_hash = hash_login_password(&test_argon2, "password123");
        assert!(test_password_hash.is_ok());
    }
}

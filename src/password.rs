use crate::crypt;
use age::{
    pq::{Identity, Recipient},
    secrecy::SecretString,
};
use turso::Connection;

/// A decrypted password being displayed on the stored password list
#[derive(Debug, Default, PartialEq)]
pub struct Password {
    pub url: String,
    pub username: String,
    pub password: String,
}

/// An encrypted password stored in the database
#[derive(Debug, PartialEq)]
pub struct PasswordEncrypted {
    pub url: Vec<u8>,
    pub username: Vec<u8>,
    pub password: Vec<u8>,
}

impl Password {
    /// Create a new password
    const fn new(url: String, username: String, password: String) -> Self {
        Self {
            url,
            username,
            password,
        }
    }

    /// Encrypt plaintext password struct and return a PasswordEncrypted
    pub fn encrypt(&self, key: &Recipient) -> Result<PasswordEncrypted, age::EncryptError> {
        Ok(PasswordEncrypted {
            url: crypt::encrypt(key, &self.url)?,
            username: crypt::encrypt(key, &self.username)?,
            password: crypt::encrypt(key, &self.password)?,
        })
    }
}

impl PasswordEncrypted {
    pub fn new(url: Vec<u8>, username: Vec<u8>, password: Vec<u8>) -> Self {
        Self {
            url,
            username,
            password,
        }
    }

    /// Get passwords from the database and return a vector of Password structs
    pub async fn get_passwords(
        db: &Connection,
        key: &Identity,
    ) -> turso::Result<Vec<PasswordEncrypted>> {
        let mut result = db.query("SELECT * FROM passwords", ()).await?;
        let mut passwords = vec![];
        while let Some(row) = result.next().await? {
            passwords.push(PasswordEncrypted::new(
                row.get::<Vec<u8>>(0).expect("Failed to get URL value."),
                row.get::<Vec<u8>>(1).expect("Failed to get username value"),
                row.get::<Vec<u8>>(2).expect("Failed to get password value"),
            ));
        }
        Ok(passwords)
    }

    //
    pub fn decrypt(&self, key: &Identity) -> Result<Password, age::DecryptError> {
        Ok(Password {
            url: crypt::decrypt(key, &self.url)?
                .try_into()
                .expect("Failed to convert decrypted chars to String decrypting url"),
            username: crypt::decrypt(key, &self.username)?
                .try_into()
                .expect("Failed to convert decrypted chars to String decrypting username"),
            password: crypt::decrypt(key, &self.password)?
                .try_into()
                .expect("Failed to convert characters to string"),
        })
    }

    /// Store this instance of Password
    pub async fn store(&self, db: &Connection) -> turso::Result<u64> {
        Ok(db
            .execute(
                "INSERT INTO passwords VALUES (?, ?, ?);",
                (
                    self.url.clone(),
                    self.username.clone(),
                    self.password.clone(),
                ),
            )
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        crypt,
        db::PasswordDb,
        password::{Password, PasswordEncrypted},
    };

    fn generate_test_passwords() -> Vec<Password> {
        vec![
            Password::new(
                "www.test.com".to_string(),
                "test-user-1".to_string(),
                "password123".to_string(),
            ),
            Password::new(
                "www.test.com".to_string(),
                "test-user-2".to_string(),
                "password123".to_string(),
            ),
            Password::new(
                "www.test.com".to_string(),
                "test-user-3".to_string(),
                "password123".to_string(),
            ),
        ]
    }

    #[tokio::test]
    async fn test_store() {
        let key = crypt::generate_key();
        let pub_key = crypt::generate_pub_key(&key);

        // Create test password table
        PasswordDb::new("test_1.db".to_string())
            .create_password_table()
            .await
            .unwrap();

        let test_db = PasswordDb::new(String::from("test_1.db"))
            .build()
            .await
            .unwrap();

        let db_conn = test_db.connect().unwrap();
        let test_password = Password::new(
            String::from("www.test.com"),
            String::from("testusername"),
            String::from("password123"),
        );

        let result = test_password
            .encrypt(&pub_key)
            .unwrap()
            .store(&db_conn)
            .await
            .unwrap();

        assert_eq!(result, 1);

        // Clean up after testing
        std::fs::remove_file("test_1.db").expect("Failed to remove test database file");
        std::fs::remove_file("test_1.db-wal").expect("Failed to remove test database file");
    }

    #[tokio::test]
    async fn test_get_passwords() {
        let key = crypt::generate_key();
        let pub_key = crypt::generate_pub_key(&key);

        // Create test password table
        PasswordDb::new("test_2.db".to_string())
            .create_password_table()
            .await
            .unwrap();
        let table = PasswordDb::new(String::from("test_2.db"))
            .build()
            .await
            .unwrap();
        let conn = table.connect().unwrap();

        for password in generate_test_passwords() {
            password
                .encrypt(&pub_key)
                .unwrap()
                .store(&conn)
                .await
                .unwrap();
        }

        let result = PasswordEncrypted::get_passwords(&conn, &key).await.unwrap();

        assert_eq!(result.len(), 3);

        for (i, password_encrypted) in result.iter().enumerate() {
            assert_eq!(
                password_encrypted.decrypt(&key).unwrap(),
                generate_test_passwords()[i]
            );
        }

        // Clean up after testing
        std::fs::remove_file("test_2.db").expect("Failed to remove test database file");
        std::fs::remove_file("test_2.db-wal").expect("Failed to remove test database file");
    }

    #[test]
    fn test_password_encrypt_and_decrypt() {
        let private_key = crypt::generate_key();
        let pub_key = crypt::generate_pub_key(&private_key);
        let test_password = Password::new(
            "https://www.beans.com".to_string(),
            "test-username".to_string(),
            "pasword1234".to_string(),
        );
        let test_password_encrypted = test_password.encrypt(&pub_key).unwrap();
        let test_passwrod_decrypted = test_password_encrypted.decrypt(&private_key).unwrap();
        assert_eq!(test_passwrod_decrypted, test_password);
    }
}

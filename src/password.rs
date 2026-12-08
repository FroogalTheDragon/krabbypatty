use turso::Connection;

use crate::crypt;

#[derive(Debug, Default, PartialEq)]
pub struct Password {
    pub url: String,
    pub username: String,
    pub password: String,
}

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

    /// Get passwords from the database and return a vector of Password structs
    pub async fn get_passwords(db: &Connection) -> turso::Result<Vec<Password>> {
        let mut result = db.query("SELECT * FROM passwords", ()).await?;
        let mut passwords = vec![];
        while let Some(row) = result.next().await.unwrap() {
            passwords.push(Password::new(
                row.get::<String>(0).expect("Failed to get URL value."),
                row.get::<String>(1).expect("Failed to get username value"),
                row.get::<String>(2).expect("Failed to get password value"),
            ));
        }
        Ok(passwords)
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
}

#[cfg(test)]
mod tests {
    use crate::{db::PasswordDb, password::Password};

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

    fn cleanup_tests() {
        std::fs::remove_file("test.db").unwrap();
        std::fs::remove_file("test.db-wal").unwrap();
    }

    #[tokio::test]
    async fn test_store() {
        PasswordDb::new("test.db".to_string())
            .create_password_table()
            .await
            .unwrap();

        let test_db = PasswordDb::new(String::from("test.db"))
            .build()
            .await
            .unwrap();

        let db_conn = test_db.connect().unwrap();
        let test_password = Password::new(
            String::from("www.test.com"),
            String::from("testusername"),
            String::from("password123"),
        );

        let result = test_password.store(&db_conn).await.unwrap();

        assert_eq!(result, 1);
        cleanup_tests();
    }

    #[tokio::test]
    async fn test_get_passwords() {
        PasswordDb::new("test.db".to_string())
            .create_password_table()
            .await
            .unwrap();
        let table = PasswordDb::new(String::from("test.db"))
            .build()
            .await
            .unwrap();
        let conn = table.connect().unwrap();

        for password in generate_test_passwords() {
            password.store(&conn).await.unwrap();
        }

        let result = Password::get_passwords(&conn).await.unwrap();

        for (i, password) in result.iter().enumerate() {
            assert_eq!(*password, generate_test_passwords()[i]);
        }
        cleanup_tests();
    }
}

use turso::{Builder, Database};

pub struct PasswordDb {
    path: String,
}

impl PasswordDb {
    /// Create a new password database
    pub fn new(path: String) -> Self {
        Self { path }
    }

    /// Build and return a database that you can connect to
    pub async fn build(&self) -> turso::Result<Database> {
        Ok(Builder::new_local(&self.path).build().await?)
    }

    /// Create the password table
    pub async fn create_password_table(&self) -> turso::Result<()> {
        self.build()
            .await?
            .connect()?
            .execute(
                "CREATE TABLE IF NOT EXISTS passwords (
            url TEXT NOT NULL,
            username TEXT NOT NULL,
            password TEXT NOT NULL
        )",
                (),
            )
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cleanup_tests() {
        std::fs::remove_file("test.db").unwrap();
        std::fs::remove_file("test.db-wal").unwrap();
    }

    #[tokio::test]
    async fn test_create_password_table() {
        // Create and connect to test database
        let test_db = PasswordDb::new("test.db".into());
        let test_db_handle = test_db.build().await.unwrap();
        let db_conn = test_db_handle.connect().unwrap();

        // Define our expected test values
        let expected_values = vec!["url", "username", "password"];

        // Create test password table
        test_db.create_password_table().await.unwrap();

        // Get info on the table we just created
        let mut query = db_conn
            .query("PRAGMA table_info(passwords)", ())
            .await
            .unwrap();

        // Make sure each column name in the table matches our expected values
        let mut index = 0;
        while let Some(row) = query.next().await.unwrap() {
            let column_name: String = row.get(1).unwrap();
            assert_eq!(column_name, expected_values[index]);
            index += 1;
        }

        // Clean up after tests
        cleanup_tests();
    }
}

use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::{User, Transaction};

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await?;
        
        // Create tables if they don't exist
        let create_users_table = r#"
            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY NOT NULL,
                username TEXT UNIQUE NOT NULL,
                password_hash TEXT NOT NULL,
                balance REAL NOT NULL DEFAULT 0.0,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )
        "#;

        let create_transactions_table = r#"
            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY NOT NULL,
                user_id TEXT NOT NULL,
                transaction_type TEXT NOT NULL CHECK (transaction_type IN ('buy', 'sell')),
                amount REAL NOT NULL,
                timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (user_id) REFERENCES users (id)
            )
        "#;

        let create_indexes = r#"
            CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);
            CREATE INDEX IF NOT EXISTS idx_transactions_user_id ON transactions(user_id);
            CREATE INDEX IF NOT EXISTS idx_transactions_timestamp ON transactions(timestamp);
        "#;

        sqlx::query(create_users_table).execute(&pool).await?;
        sqlx::query(create_transactions_table).execute(&pool).await?;
        sqlx::query(create_indexes).execute(&pool).await?;
        
        Ok(Self { pool })
    }

    pub async fn create_user(&self, user: &User) -> Result<()> {
        sqlx::query(
            "INSERT INTO users (id, username, password_hash, balance) VALUES (?, ?, ?, ?)"
        )
        .bind(&user.id)
        .bind(&user.username)
        .bind(&user.password_hash)
        .bind(user.balance)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_user_by_username(&self, username: &str) -> Result<Option<User>> {
        let row = sqlx::query(
            "SELECT id, username, password_hash, balance, created_at FROM users WHERE username = ?"
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(User {
                id: row.get("id"),
                username: row.get("username"),
                password_hash: row.get("password_hash"),
                balance: row.get("balance"),
                created_at: row.get("created_at"),
            })),
            None => Ok(None),
        }
    }

    pub async fn get_user_by_id(&self, user_id: &str) -> Result<Option<User>> {
        let row = sqlx::query(
            "SELECT id, username, password_hash, balance, created_at FROM users WHERE id = ?"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(User {
                id: row.get("id"),
                username: row.get("username"),
                password_hash: row.get("password_hash"),
                balance: row.get("balance"),
                created_at: row.get("created_at"),
            })),
            None => Ok(None),
        }
    }

    pub async fn update_user_balance(&self, user_id: &str, new_balance: f64) -> Result<()> {
        sqlx::query("UPDATE users SET balance = ? WHERE id = ?")
        .bind(new_balance)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn create_transaction(&self, transaction: &Transaction) -> Result<()> {
        sqlx::query(
            "INSERT INTO transactions (id, user_id, transaction_type, amount) VALUES (?, ?, ?, ?)"
        )
        .bind(&transaction.id)
        .bind(&transaction.user_id)
        .bind(&transaction.transaction_type)
        .bind(transaction.amount)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_user_transactions(&self, user_id: &str) -> Result<Vec<Transaction>> {
        let rows = sqlx::query(
            "SELECT id, user_id, transaction_type, amount, timestamp FROM transactions WHERE user_id = ? ORDER BY timestamp DESC"
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let transactions = rows
            .into_iter()
            .map(|row| Transaction {
                id: row.get("id"),
                user_id: row.get("user_id"),
                transaction_type: row.get("transaction_type"),
                amount: row.get("amount"),
                timestamp: row.get("timestamp"),
            })
            .collect();

        Ok(transactions)
    }

    pub async fn get_user_balance(&self, user_id: &str) -> Result<f64> {
        let row = sqlx::query("SELECT balance FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get("balance"))
    }
}

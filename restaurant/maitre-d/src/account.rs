use rand::RngExt;
use rusqlite::{Connection, params};

pub struct SessionID(pub u128);
pub struct AccountID(pub u128);
pub struct RoomID(pub u128);

pub struct AccountReader {
    connection: Connection,
}

pub enum SessionState<T> {
    Valid(T),
    Expired,
    NotFound,
}

impl AccountReader {
    pub fn new(connection: Connection) -> Self {
        Self { connection }
    }

    pub fn session_lookup(
        &self,
        session: SessionID,
        timestamp: jiff::Timestamp,
    ) -> SessionState<AccountID> {
        let result = self.connection.query_row(
            "SELECT (user_id, expired_at) FROM sessions WHERE session_id = ?1",
            params![session.0.to_le_bytes()],
            |x| {
                let is_expired = x
                    .get(1)
                    .map(|expired_at: i64| expired_at < timestamp.as_second());
                let user_id = x.get(0).map(|user_id| u128::from_le_bytes(user_id));
                is_expired.and_then(|is_expired| user_id.map(|user_id| (user_id, is_expired)))
            },
        );
        match result {
            Ok((user_id, false)) => SessionState::Valid(AccountID(user_id)),
            Ok((_, true)) => SessionState::Expired,
            _ => SessionState::NotFound,
        }
    }
}

pub struct AccountWriter {
    connection: Connection,
}

impl AccountWriter {
    pub fn new(connection: Connection) -> rusqlite::Result<Self> {
        connection.execute(
            "
            CREATE TABLE IF NOT EXISTS accounts (
                user_id BLOB PRIMARY KEY,
                username TEXT NOT NULL UNIQUE,
                pwd_hash BLOB NOT NULL,
                user_meta BLOB NOT NULL,
            )

            CREATE TABLE IF NOT EXISTS sessions (
                session_id BLOB PRIMARY KEY,
                user_id BLOB NOT NULL,
                expired_at INTEGER NOT NULL
            )

            CREATE TABLE IF NOT EXISTS rooms (
               	room_id BLOB PRIMARY KEY,
               	room_meta BLOB NOT NULL,
               	owner BLOB NOT NULL
            )
        ",
            [],
        )?;
        Ok(Self { connection })
    }

    pub fn register(
        &mut self,
        username: &str,
        password: &str,
        meta: &[u8],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pwdhash = {
            let pwdhash = argon2::PasswordHash::new(password)?;
            pwdhash
                .hash
                .ok_or("what the f**k how can hash be empty?".to_string())?
        };
        let user_id: u128 = {
            let mut rng = rand::rng();
            rng.random()
        };

        self.connection.execute(
            "INSERT INTO accounts (user_id, username, pwd_hash, user_meta) VALUES (?1, ?2, ?3, ?4)",
            params![user_id.to_le_bytes(), username, pwdhash.as_bytes(), meta],
        )?;

        Ok(())
    }
}

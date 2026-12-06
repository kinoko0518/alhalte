use std::collections::HashMap;

use nohash_hasher::IntMap;
use rand::random;
use rusqlite::{Connection, params};

use crate::banquette::id::StateID;

pub struct StateMachine {
    connection: Connection,
    incrn: u64,
    dirtybuffer: IntMap<u64, (StateID, String, Option<Vec<u8>>)>,
    seq: IntMap<u64, u64>,
}

pub struct StateV {
    pub seq: u64,
    pub incrn: u64,
    pub value: Vec<u8>,
}

impl StateMachine {
    pub fn new(connection: Connection) -> rusqlite::Result<Self> {
        connection.execute(
            "
            CREATE TABLE IF NOT EXISTS states (
                manifest_id INTEGER NOT NULL,
                state_id INTEGER NOT NULL,
                key TEXT NOT NULL,
                value BLOB NOT NULL,
                PRIMARY KEY (manifest_id, state_id, key)
            );
        ",
            [],
        )?;
        Ok(Self {
            connection,
            incrn: random(),
            dirtybuffer: IntMap::default(),
            seq: IntMap::default(),
        })
    }

    pub fn key_id(state: StateID, key: &str) -> u64 {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&state.to_u64().to_le_bytes());
        hasher.update(key.as_bytes());
        let hash: [u8; 8] = hasher.finalize().as_bytes()[..8].try_into().unwrap();
        u64::from_le_bytes(hash)
    }

    fn get_seq(&self, hash: &u64) -> u64 {
        self.seq.get(hash).cloned().unwrap_or(0)
    }

    pub fn mut_state(&mut self, state: StateID, key: String, value: Option<Vec<u8>>) {
        let hash = Self::key_id(state, &key);
        let oldseq = self.get_seq(&hash);

        if let Some(_) = self.dirtybuffer.insert(hash, (state, key, value)) {
            self.seq.insert(hash, oldseq + 1);
        }
    }

    pub fn flush(&mut self) -> rusqlite::Result<()> {
        if self.dirtybuffer.is_empty() {
            return Ok(());
        }
        let tx = self
            .connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        {
            let mut upsert_stmt = tx.prepare_cached(
                "INSERT INTO states (manifest_id, state_id, key, value)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(manifest_id, state_id, key) DO UPDATE SET value = excluded.value",
            )?;
            let mut delete_stmt = tx.prepare_cached(
                "DELETE FROM states WHERE manifest_id = ?1 AND state_id = ?2 AND key = ?3",
            )?;

            for (s, k, v) in self.dirtybuffer.values() {
                let (manifest, state) = s.to_tuple();
                match v {
                    Some(val) => {
                        upsert_stmt.execute(rusqlite::params![
                            manifest,
                            state,
                            k,
                            val.as_slice()
                        ])?;
                    }
                    None => {
                        delete_stmt.execute(rusqlite::params![manifest, state])?;
                    }
                }
            }
        }

        tx.commit()?;
        self.dirtybuffer.clear();
        Ok(())
    }

    pub fn read(&self, state: StateID) -> rusqlite::Result<HashMap<String, StateV>> {
        let mut stmt = self.connection.prepare_cached(
            "SELECT key value FROM states WHERE manifest_id = $1 AND state_id = $2",
        )?;
        let (m, s) = state.to_tuple();

        stmt.query_map(params![m, s], |row| {
            let key: String = row.get(0)?;
            let hash = Self::key_id(state, &key);

            let value: Vec<u8> = self
                .dirtybuffer
                .get(&hash)
                .map(|x| x.2.clone())
                .flatten()
                .unwrap_or(row.get(1)?);

            let seq = self.get_seq(&hash);
            let incrn = self.incrn;

            Ok((key, StateV { seq, incrn, value }))
        })?
        .collect()
    }
}

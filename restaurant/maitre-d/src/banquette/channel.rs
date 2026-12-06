use nohash_hasher::IntMap;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaChaRng;
use rusqlite::{Connection, Row, params};

use crate::{account::AccountID, banquette::id::ChannelID};

pub struct ChannelMachine {
    rng: ChaChaRng,
    connection: Connection,
    seq: IntMap<u64, u32>,
}

pub struct SentMessage {
    pub payload: Vec<u8>,
}

type Entropy = [u8; 32];

pub struct ReceptMessage {
    pub timestamp: i64,
    pub account_id: AccountID,
    pub entropy: Entropy,
    pub payload: Vec<u8>,
}

fn message_row_to_message(row: &Row) -> rusqlite::Result<(u32, ReceptMessage)> {
    let seq: u32 = row.get(0)?;
    let timestamp: i64 = row.get(1)?;
    let entropy: Entropy = row.get(2)?;
    let account_id = {
        let raw: [u8; 16] = row.get(3)?;
        AccountID(u128::from_le_bytes(raw))
    };
    let payload: Vec<u8> = row.get(4)?;
    let message = ReceptMessage {
        timestamp,
        account_id,
        entropy,
        payload,
    };

    Ok((seq, message))
}

impl ChannelMachine {
    pub fn new(connection: Connection, seed: [u8; 32]) -> rusqlite::Result<Self> {
        connection.execute(
            "
            CREATE TABLE IF NOT EXISTS messages (
                manifest_id INTEGER NOT NULL,
                channel_id INTEGER NOT NULL,
                seq INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                entropy BLOB NOT NULL,
                account_id BLOB NOT NULL,
                payload BLOB NOT NULL,
                PRIMARY KEY (channel_id, seq)
            );
        ",
            [],
        )?;
        let rng = ChaChaRng::from_seed(seed);
        let seq = IntMap::default();

        Ok(Self {
            connection,
            rng,
            seq,
        })
    }

    fn termination_db(&self, channel: ChannelID) -> rusqlite::Result<u32> {
        self.connection
            .execute(
                "SELECT MAX(seq) FROM messages WHERE manifest_id = ?1 AND channel_id = ?2;",
                params![channel.manifest.0, channel.channel],
            )
            .map(|x| x as u32)
    }

    pub fn termination(&mut self, channel: ChannelID) -> rusqlite::Result<u32> {
        let id = channel.to_u64();
        if let Some(c) = self.seq.get(&id) {
            Ok(*c)
        } else {
            let c = self.termination_db(channel)?;
            self.seq.insert(id, c);
            Ok(c)
        }
    }

    pub fn append(&mut self, message: &ReceptMessage, channel: ChannelID) -> rusqlite::Result<()> {
        let sql = "
        INSERT INTO messages (
            manifest_id, channel_id, seq,
            timestamp, entropy, account_id, payload
        ) VALUES (
            ?1, ?2, ?3,
            ?4, ?5, ?6, ?7
        );";
        let termination = self.termination(channel)?;
        let entropy = {
            let mut bytes = [0_u8; size_of::<Entropy>()];
            self.rng.fill_bytes(&mut bytes);
            bytes
        };

        self.connection.execute(
            sql,
            params![
                channel.manifest.0,
                channel.channel,
                termination,
                message.timestamp,
                entropy,
                message.account_id.0.to_le_bytes(),
                message.payload,
            ],
        )?;
        Ok(())
    }

    pub fn read(
        &self,
        channel: ChannelID,
        from: u32,
    ) -> rusqlite::Result<Vec<(u32, ReceptMessage)>> {
        let sql = "
            SELECT (
                seq, timestamp, entropy,
                account_id, payload
            ) FROM messages WHERE
                manifest_id = ?1
                AND channel_id = ?2
                AND seq >= $3
                ORDER BY seq;
        ";
        let mut stmt = self.connection.prepare(sql)?;
        stmt.query_map(
            params![channel.manifest.0, channel.channel, from],
            message_row_to_message,
        )?
        .collect()
    }
}

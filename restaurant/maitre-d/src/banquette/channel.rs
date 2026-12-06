use nohash_hasher::IntMap;
use rand::SeedableRng;
use rand_chacha::ChaChaRng;
use rusqlite::{Connection, params};

use crate::{account::AccountID, banquette::id::ChannelID};

pub struct ChannelMachine {
    rng: ChaChaRng,
    connection: Connection,
    seq: IntMap<u64, u32>,
}

pub struct Message {
    pub payload: Vec<u8>,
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

    pub fn append(
        &mut self,
        channel: ChannelID,
        message: &Message,
        now: jiff::Timestamp,
        account_id: AccountID,
    ) -> rusqlite::Result<()> {
        let timestamp = now.as_second();
        let sql = "
        INSERT INTO messages (
            manifest_id, channel_id, seq,
            timestamp, entropy, account_id, payload
        ) VALUES (
            ?1, ?2, ?3,
            ?4, ?5, ?6, ?7
        )";
        let entropy = {
            let higher = self.rng.get_stream() as u128;
            let lower = self.rng.get_stream() as u128;
            (higher << 64 | lower).to_le_bytes()
        };
        let termination = self.termination(channel)?;

        self.connection.execute(
            sql,
            params![
                channel.manifest.0,
                channel.channel,
                termination,
                timestamp,
                entropy,
                account_id.0.to_le_bytes(),
                message.payload,
            ],
        )?;
        Ok(())
    }
}

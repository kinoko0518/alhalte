use nohash_hasher::IntMap;
use rusqlite::{Connection, params};

use crate::id::ChannelID;

pub struct ChannelMachine {
    connection: Connection,
    entropy: u128,
    seq: IntMap<u64, u32>,
}

struct Message {
    payload: Vec<u8>,
}

impl ChannelMachine {
    pub fn new(connection: Connection, seed: u128) -> rusqlite::Result<Self> {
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

        Ok(Self {
            connection,
            entropy: seed,
            seq: IntMap::default(),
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

    pub fn append(&mut self, channel: ChannelID, message: Message) -> rusqlite::Result<()> {
        self.connection.Ok(())
    }
}

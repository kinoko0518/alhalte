use rusqlite::Connection;

struct SessionID(u128);
struct AccountID(u128);

pub struct AccountWriter {
    connection: Connection,
}

impl AccountWriter {
    pub fn new() {}
}

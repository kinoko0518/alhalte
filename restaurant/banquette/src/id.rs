#[derive(Clone, Copy)]
pub struct ManifestID(u32);

#[derive(Clone, Copy)]
pub struct ChannelID((ManifestID, u32));
#[derive(Clone, Copy)]
pub struct StateID((ManifestID, u32));

impl ChannelID {
    pub fn to_u64(self) -> u64 {
        let (m, c) = self.0;
        (m.0 as u64) << 32 | c as u64
    }

    pub fn to_tuple(self) -> (u32, u32) {
        let (m, c) = self.0;
        (m.0, c)
    }
}

impl StateID {
    pub fn to_u64(self) -> u64 {
        let (m, s) = self.0;
        (m.0 as u64) << 32 | s as u64
    }

    pub fn to_tuple(self) -> (u32, u32) {
        let (m, s) = self.0;
        (m.0, s)
    }
}

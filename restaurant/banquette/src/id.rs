#[derive(Clone, Copy)]
pub struct ManifestID(pub u32);

#[derive(Clone, Copy)]
pub struct ChannelID {
    pub manifest: ManifestID,
    pub channel: u32,
}
#[derive(Clone, Copy)]
pub struct StateID {
    pub manifest: ManifestID,
    pub channel: u32,
}

impl ChannelID {
    pub fn to_u64(self) -> u64 {
        (self.manifest.0 as u64) << 32 | self.channel as u64
    }

    pub fn to_tuple(self) -> (u32, u32) {
        (self.manifest.0, self.channel)
    }
}

impl StateID {
    pub fn to_u64(self) -> u64 {
        (self.manifest.0 as u64) << 32 | self.channel as u64
    }

    pub fn to_tuple(self) -> (u32, u32) {
        (self.manifest.0, self.channel)
    }
}

use ext4_view::Ext4Read;

use std::error::Error;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

pub struct Reader {
    pub file: File,
    pub start_offset: u64,
    pub end_offset: u64,
}

impl Ext4Read for Reader {
    fn read(&mut self, i: u64, dst: &mut [u8]) -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
        let j = i
            .checked_add(dst.len() as u64)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;

        if j > self.end_offset {
            return Err(Box::new(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "read past end of partition",
            )));
        }

        self.file.seek(SeekFrom::Start(self.start_offset + i))?;
        self.file.read_exact(dst)?;
        Ok(())
    }
}

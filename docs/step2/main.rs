use ext4_view::{Ext4, Ext4Read};
use mbrman::MBR;
use std::error::Error;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

struct PartitionReader {
    file: File,
    start_byte: u64,
    len_bytes: u64,
}

impl PartitionReader {
    fn from_mbr_partition(mut file: File, sector_size: u32, partition_idx: usize) -> io::Result<Self> {
        let mbr = MBR::read_from(&mut file, sector_size)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let part = &mbr[partition_idx]; // 1-based index (1..=4) for primary partitions
        if !part.is_used() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "Partition is unused"));
        }

        let sector_size = u64::from(mbr.sector_size);
        Ok(Self {
            file,
            start_byte: u64::from(part.starting_lba) * sector_size,
            len_bytes: u64::from(part.sectors) * sector_size,
        })
    }
}

impl Ext4Read for PartitionReader {
    fn read(&mut self, start_byte: u64, dst: &mut [u8]) -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
        let end_byte = start_byte
            .checked_add(dst.len() as u64)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;

        if end_byte > self.len_bytes {
            return Err(Box::new(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "read past end of partition",
            )));
        }

        self.file.seek(SeekFrom::Start(self.start_byte + start_byte))?;
        self.file.read_exact(dst)?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("disk.img")?;
    
    // Open primary partition #1 with standard 512-byte sectors
    let reader = PartitionReader::from_mbr_partition(file, 512, 1)?;
    let fs = Ext4::load(Box::new(reader))?;

    // Inspect the filesystem
    for entry in fs.read_dir("/")? {
        let entry = entry?;
        println!("{}", entry.path().display());
    }

    let content = fs.read_to_string("/etc/hostname")?;
    println!("Hostname: {content}");

    Ok(())
}

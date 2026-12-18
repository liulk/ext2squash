use std::fs::File;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut f = File::open("disk.img")?;
    let sector_size = 512;
    let mbr = mbrman::MBR::read_from(&mut f, sector_size)?;

    // 1. Primary (and extended) partitions: slots 1..=4 in MBR conventions
    for (i, p) in mbr.iter() {
        if p.is_used() {
            println!(
                "primary #{}: sys=0x{:02x}, start_lba={}, sectors={}, bytes={}",
                i,
                p.sys,
                p.starting_lba,
                p.sectors,
                u64::from(p.sectors) * u64::from(mbr.sector_size)
            );
        }
    }

    // 2. Logical partitions: EBR chain (numbered 5+ in tools like fdisk)
    for (idx, lp) in mbr.logical_partitions.iter().enumerate() {
        let p = &lp.partition;
        println!(
            "logical #{}: sys=0x{:02x}, start_lba={}, sectors={}, ebr_lba={}",
            idx + 5,
            p.sys,
            p.starting_lba,
            p.sectors,
            lp.absolute_ebr_lba
        );
    }

    Ok(())
}

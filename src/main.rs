use std::fs::File;
use std::error::Error;
use std::io::BufWriter;
use std::path::PathBuf;
use std::time::Duration;

use backhand::compression::Compressor;
use backhand::{FilesystemCompressor, FilesystemWriter, NodeHeader};
use clap::{Parser, ValueEnum};
use ext2squash::{ptypes, slice};
use ext4_view::{self, Ext4, FileType};
use indicatif::{ProgressBar, ProgressStyle};
use mbrman::{self, MBR};

#[derive(Parser, Debug)]
#[command(version, about = "Convert Ext2/3/4 to SquashFS")]
struct Args {
    /// Input disk or filesystem image.
    #[arg(short, long)]
    input: String,

    /// Output SquashFS image.  If omitted, replace the input filename
    /// with the extension with ".squashfs"
    #[arg(short, long, default_value_t = String::new())]
    output: String,

    /// List disk image partition table instead of converting.
    #[arg(short, long, default_value_t = false)]
    list: bool,

    /// Specify the partition in the input image to extract EXT2/3/4.
    /// Primary partitions are numbered 1-4, and logical partitions
    /// are numbered from 5.  If omitted, will search for the first
    /// partition with a Linux filesystem.
    #[arg(short, long, default_value_t = 0)]
    partition: usize,

    /// Sector size in bytes.
    #[arg(short, long, default_value_t = 512)]
    sector_size: u32,

    /// Choose compression algorithm.
    #[arg(short, long, value_enum, default_value_t = Compression::Zstd)]
    compress: Compression,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum, Debug)]
enum Compression {
    Gzip,
    Lz4,
    Xz,
    Zstd,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let output = if args.output == "" {
        let mut path = PathBuf::from(args.input.clone());
        path.set_extension("squashfs");
        path.to_string_lossy().into_owned()
    } else {
        args.output
    };

    let mut f = File::open(args.input)?;
    let e4fs: Ext4 = match mbrman::MBR::read_from(&mut f, args.sector_size) {
        Ok(mbr) => {
            if args.list {
                list_partitions(&mbr);
                return Ok(());
            }
            ext4_partition(&mbr, f, args.partition)?
        }
        Err(e @ mbrman::Error::InvalidSignature) => {
            if args.list {
                return Err(Box::new(e));
            }
            Ext4::load(Box::new(f))?
        }
        Err(e) => {
            return Err(Box::new(e));
        }
    };

    let mut writer = FilesystemWriter::default();
    let compressor = match args.compress {
        Compression::Gzip => Compressor::Gzip,
        Compression::Lz4 => Compressor::Lz4,
        Compression::Xz => Compressor::Xz,
        Compression::Zstd => Compressor::Zstd,
    };
    let fscomp = FilesystemCompressor::new(compressor, None)?;
    writer.set_compressor(fscomp);

    let sp = ProgressBar::new_spinner();
    sp.enable_steady_tick(Duration::from_millis(80));
    sp.set_style(
        ProgressStyle::with_template("{spinner:.green} {msg}").unwrap(),
    );

    if let Err(err) = walk(&sp, &e4fs, ext4_view::Path::new("/"), &mut writer) {
        sp.abandon();
        return Err(err);
    }

    let out_file = File::create(output.clone())?;
    let out_writer = BufWriter::new(out_file);
    let mut sp_writer = sp.wrap_write(out_writer);

    sp.set_style(
        ProgressStyle::with_template("{spinner:.green} {msg}\n  [{elapsed_precise}] {bytes} written ({bytes_per_sec})")
            .unwrap(),
    );
    sp.reset_elapsed();
    sp.set_message(format!("Writing SquashFS: {}", output));

    if let Err(err) = writer.write(&mut sp_writer) {
        sp.abandon();
        return Err(Box::new(err));
    }

    sp.set_style(
        ProgressStyle::with_template("{spinner:.green} {msg}").unwrap(),
    );
    sp.finish_with_message("Done");
    Ok(())
}

fn list_partitions(mbr: &MBR) {
   // 1. Primary (and extended) partitions: slots 1..=4 in MBR conventions
    for (i, p) in mbr.iter() {
        let active: &str = match p.is_active() {
            true => " (bootable)",
            false => "",
        };
        println!(
            "primary {}{}: start_lba={}, sectors={}, bytes={}: {}",
            i,
            active,
            p.starting_lba,
            p.sectors,
            u64::from(p.sectors) * u64::from(mbr.sector_size),
            ptypes::to_str(p.sys),
        );
    }

    // 2. Logical partitions: EBR chain (numbered 5+ in tools like fdisk)
    for (i, lp) in mbr.logical_partitions.iter().enumerate() {
        let p = &lp.partition;
        println!(
            "logical {}: start_lba={}, ebr_lba={}, sectors={}, bytes={}: {}",
            i + 5,
            p.starting_lba,
            lp.absolute_ebr_lba,
            p.sectors,
            u64::from(p.sectors) * u64::from(mbr.sector_size),
            ptypes::to_str(p.sys),
        );
    }
}

fn ext4_partition(mbr: &MBR, file: File, partition: usize) -> Result<Ext4, Box<dyn Error>> {
    let (i, p) = match partition {
        0 => {
            let i = find_linux_partition(mbr)?;
            return ext4_partition(mbr, file, i);
        }
        1..=4 => (partition, &mbr[partition]),
        5.. => {
            let i = partition - 5;
            let l = mbr.logical_partitions.len();
            if i >= l {
                return Err(format!("logical partition out of bounds: {} > {}", i+5, l+4).into());
            }
            (partition, &mbr.logical_partitions[partition].partition)
        },
    };

    if p.is_unused() {
        return Err(format!("partition {} is unused", i).into());
    }
    if !is_linux(p.sys) {
        return Err(format!("partition {} of type {} is not supported", i, ptypes::to_str(p.sys)).into());
    }

    let start_offset = u64::from(p.starting_lba) * u64::from(mbr.sector_size);
    let size = u64::from(p.sectors) * u64::from(mbr.sector_size);
    let end_offset = start_offset + size;
    let g = slice::Reader{file, start_offset, end_offset};
    Ok(Ext4::load(Box::new(g))?)
}

fn is_linux(sys: u8) -> bool {
    match sys {
        ptypes::FS_LINUX | ptypes::FS_LINUX_HIDDEN => true,
        _ => false,
    }
}

fn find_linux_partition(mbr: &MBR) -> Result<usize, Box<dyn Error>> {
    for (i, p) in mbr.iter() {
        if p.is_used() && is_linux(p.sys) {
            return Ok(i);
        }
    }
    for (i, lp) in mbr.logical_partitions.iter().enumerate() {
        let p = &lp.partition;
        if p.is_used() && is_linux(p.sys) {
            return Ok(i + 5);
        }
    }
    return Err(format!("no Linux partition found!").into());
}

fn walk<'a>(
    sp: &ProgressBar,
    ext4: &'a Ext4,
    dir_path: ext4_view::Path,
    writer: &mut FilesystemWriter<'a, 'a, 'a>,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in ext4.read_dir(dir_path)? {
        let entry = entry?;
        let name = entry.file_name();

        // Skip "." and ".."
        if name == "." || name == ".." {
            continue;
        }

        let full_path = entry.path();
        // Use symlink_metadata so symlinks aren't followed during traversal
        let meta = ext4.symlink_metadata(&full_path)?;
        let h = header(&meta);
        let target_path = full_path.to_str()?;

        sp.set_message(format!("Adding: {}", target_path));

        match meta.file_type() {
            FileType::Directory => {
                writer.push_dir(target_path, h)?;
                walk(sp, ext4, full_path.as_path(), writer)?;
            },
            FileType::Regular => {
                // ext4_view::File implements std::io::Read, streaming
                // data during writer.write()
                let file_reader = ext4.open(&full_path)?;
                writer.push_file(file_reader, target_path, h)?;
            },
            FileType::Symlink => {
                let link_target = ext4.read_link(&full_path)?;
                let link_str = link_target.to_str()?;
                writer.push_symlink(link_str, target_path, h)?;
            },
            ft => {
                sp.suspend(|| {
                    eprintln!("Ignoring {}: {}",
                        filetype_to_str(ft), target_path);
                });
            },
        };
    }
    Ok(())
}

fn filetype_to_str(ft: FileType) -> &'static str {
    match ft {
        FileType::BlockDevice => "block device",
        FileType::CharacterDevice => "character device",
        FileType::Directory => "directory",
        FileType::Fifo => "fifo",
        FileType::Regular => "regular file",
        FileType::Socket => "socket",
        FileType::Symlink => "symlink",
    }
}

fn header(meta: &ext4_view::Metadata) -> NodeHeader {
    NodeHeader {
        // Mask out file-type bits; backhand expects permission bits
        // (e.g. 0o755)
        permissions: meta.mode() & 0o7777,
        uid: meta.uid(),
        gid: meta.gid(),
        mtime: u32::try_from(meta.modified().seconds()).unwrap_or(0),
    }
}

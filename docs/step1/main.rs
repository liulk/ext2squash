use backhand::{FilesystemWriter, NodeHeader};
use ext4_view::{Ext4, Metadata, Path as Ext4Path};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ext4_to_squashfs(Path::new("test.ext4"), Path::new("test.squashfs"))?;
    Ok(())
}

fn ext4_to_squashfs(ext4_path: &Path, squashfs_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Open the ext4 image and create an empty SquashFS writer
    let ext4 = Ext4::load_from_path(ext4_path)?;
    let mut writer = FilesystemWriter::default();

    // 2. Recursively walk from the ext4 root "/"
    copy_dir_recursive(&ext4, Ext4Path::new("/"), &mut writer)?;

    // 3. Serialize the SquashFS image to disk
    let out_file = File::create(squashfs_path)?;
    let mut out_writer = BufWriter::new(out_file);
    writer.write(&mut out_writer)?;

    Ok(())
}

fn copy_dir_recursive<'a>(
    ext4: &'a Ext4,
    dir_path: Ext4Path,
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
        let header = to_node_header(&meta);
        let target_path = full_path.to_str()?;

        if meta.is_dir() {
            writer.push_dir(target_path, header)?;
            copy_dir_recursive(ext4, full_path.as_path(), writer)?;
        } else if meta.is_symlink() {
            let link_target = ext4.read_link(&full_path)?;
            let link_str = link_target.to_str()?;
            writer.push_symlink(link_str, target_path, header)?;
        } else if meta.file_type().is_regular_file() {
            // ext4_view::File implements std::io::Read, streaming data during writer.write()
            let file_reader = ext4.open(&full_path)?;
            writer.push_file(file_reader, target_path, header)?;
        }
    }
    Ok(())
}

fn to_node_header(meta: &Metadata) -> NodeHeader {
    NodeHeader {
        // Mask out file-type bits; backhand expects permission bits (e.g. 0o755)
        permissions: meta.mode() & 0o7777,
        uid: meta.uid(),
        gid: meta.gid(),
        mtime: u32::try_from(meta.modified().seconds()).unwrap_or(0),
    }
}

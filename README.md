# ext2squash: Convert Ext2/3/4 image to SquashFS

![Logo](logo.svg)

Uses [ext4-view] ([docs][ext4-view docs]) for reading EXT4 and
[backhand] ([docs][backhand docs]) for writing SquashFS.  Supports
partitioned image file using [mbrman] ([docs][mbrman docs]).

[ext4-view]: https://github.com/nicholasbishop/ext4-view-rs
[ext4-view docs]: https://docs.rs/ext4-view
[backhand]: https://github.com/wcampbell0x2a/backhand
[backhand docs]: https://docs.rs/backhand
[mbrman]: https://github.com/rust-disk-partition-management/mbrman
[mbrman docs]: https://docs.rs/mbrman

Usage:

```shell
cargo install ext2squash

# Decompress to 2026-12-16-raspios-trixie-arm64-lite.img
unxz --keep ~/Downloads/2026-12-16-raspios-trixie-arm64-lite.img.xz

# Write squashfs to 2026-12-16-raspios-trixie-arm64-lite.squashfs
ext2squash -i ~/Downloads/2026-12-16-raspios-trixie-arm64-lite.img
```

Help:

```console
$ ext2squash --help
Convert Ext2/3/4 to SquashFS

Usage: ext2squash [OPTIONS] --input <INPUT>

Options:
  -i, --input <INPUT>              Input disk or filesystem image
  -o, --output <OUTPUT>            Output SquashFS image.  If omitted, replace the input filename with the extension with ".squashfs" [default: ""]
  -l, --list                       List disk image partition table instead of converting
  -p, --partition <PARTITION>      Specify the partition in the input image to extract EXT2/3/4. Primary partitions are numbered 1-4, and logical partitions are numbered from 5.  If omitted, will search for the first partition with a Linux filesystem [default: 0]
  -s, --sector-size <SECTOR_SIZE>  Sector size in bytes [default: 512]
  -c, --compress <COMPRESS>        Choose compression algorithm [default: zstd] [possible values: gzip, lz4, xz, zstd]
  -h, --help                       Print help
  -V, --version                    Print version
```

# Caveats

Inspiration: https://share.google/aimode/L0fEQpHIy7So9Bqdb

  * backhand squashfs compression on writing remains single-threaded.
    Xz compression takes about 8 minutes to convert a Raspberry OS
    image.  This appears to be limited by backhand.  As a workaround,
    use Zstd by default.

  * backhand keeps all SquashFS metadata in memory before writing.
    Converting the Raspberry OS image requires about 65MB memory.

  * ext4-view does not currently expose device numbers for block and
    character device files.
    <https://share.google/aimode/zXDtacXasbErlf1ka>

  * ext4-view does not currently expose xattr.
    <https://share.google/aimode/HLkdSw7CEyCktJiPs>

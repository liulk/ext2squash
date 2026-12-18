// Selected partition types from:
// https://en.wikipedia.org/wiki/Partition_type
pub const FS_UNUSED: u8 = 0;
pub const FS_FAT12: u8 = 1;
pub const FS_XENIX_ROOT: u8 = 2;
pub const FS_XENIX_USR: u8 = 3;
pub const FS_FAT16: u8 = 4;
pub const FS_EXTENDED_CHS: u8 = 5;
pub const FS_FAT16_BIG_CHS: u8 = 6;

pub const FS_HPFS: u8 = 7;
pub const FS_NTFS: u8 = 7;
pub const FS_EXFAT: u8 = 7;

pub const FS_FAT32_CHS: u8 = 0x0b;
pub const FS_FAT32_LBA: u8 = 0x0c;
pub const FS_FAT16_BIG_LBA: u8 = 0x0e;
pub const FS_EXTENDED_LBA: u8 = 0x0f;

pub const FS_HPFS_HIDDEN: u8 = 0x17;
pub const FS_NTFS_HIDDEN: u8 = 0x17;
pub const FS_EXFAT_HIDDEN: u8 = 0x17;

pub const FS_UNIX_SYSV: u8 = 0x63;
pub const FS_DRAGONFLY_BSD: u8 = 0x6c;

pub const FS_LINUX_SWAP: u8 = 0x82;

pub const FS_LINUX: u8 = 0x83;
pub const FS_LINUX_EXT2: u8 = 0x83;
pub const FS_LINUX_EXT3: u8 = 0x83;
pub const FS_LINUX_EXT4: u8 = 0x83;
pub const FS_LINUX_XFS: u8 = 0x83;
pub const FS_LINUX_BTRFS: u8 = 0x83;

pub const FS_LINUX_LVM: u8 = 0x8e;

pub const FS_LINUX_HIDDEN: u8 = 0x93;
pub const FS_LINUX_EXT2_HIDDEN: u8 = 0x93;
pub const FS_LINUX_EXT3_HIDDEN: u8 = 0x93;
pub const FS_LINUX_EXT4_HIDDEN: u8 = 0x93;
pub const FS_LINUX_XFS_HIDDEN: u8 = 0x93;
pub const FS_LINUX_BTRFS_HIDDEN: u8 = 0x93;

pub const FS_FREEBSD: u8 = 0xa5;
pub const FS_OPENBSD: u8 = 0xa6;
pub const FS_APPLE_UFS: u8 = 0xa8;
pub const FS_NETBSD: u8 = 0xa9;
pub const FS_MACOS_BOOT: u8 = 0xab;
pub const FS_APPLE_RAID: u8 = 0xac;
pub const FS_APPLE_HFS: u8 = 0xaf;
pub const FS_APPLE_HFSPLUS: u8 = 0xaf;

pub const FS_GPT: u8 = 0xee;
pub const FS_EFI: u8 = 0xef;

pub const FS_LINUX_RAID: u8 = 0xfd;

pub const STR_UNKNOWN: &str = "(unknown)";

pub fn to_str(code: u8) -> &'static str {
    match code {
        FS_UNUSED => "(unused)",
        FS_FAT12 => "FAT12",
        FS_XENIX_ROOT => "XENIX (root)",
        FS_XENIX_USR => "XENIX (usr)",
        FS_FAT16 => "FAT16 (< 32MB)",
        FS_EXTENDED_CHS => "Extended Partition (CHS)",
        FS_FAT16_BIG_CHS => "FAT16 (CHS >= 32MB)",
        FS_NTFS => "HPFS/NTFS/ExFAT",
        FS_FAT32_CHS => "FAT32 (CHS)",
        FS_FAT32_LBA => "FAT32 (LBA)",
        FS_FAT16_BIG_LBA => "FAT16 (LBA >= 32MB)",
        FS_EXTENDED_LBA => "Extended Partition (LBA)",
        FS_NTFS_HIDDEN => "HPFS/NTFS/ExFAT (hidden)",
        FS_UNIX_SYSV => "UNIX SysV",
        FS_DRAGONFLY_BSD => "DragonFly BSD",
        FS_LINUX_SWAP => "Linux (swap)",
        FS_LINUX => "Linux (native EXT2/3/4, XFS, Btrfs)",
        FS_LINUX_LVM => "Linux (LVM)",
        FS_LINUX_HIDDEN => "Linux (hidden EXT2/3/4, XFS, Btrfs)",
        FS_FREEBSD => "FreeBSD",
        FS_OPENBSD => "OpenBSD",
        FS_APPLE_UFS => "Apple (UFS)",
        FS_NETBSD => "NetBSD",
        FS_MACOS_BOOT => "MacOS (boot)",
        FS_APPLE_RAID => "Apple (RAID)",
        FS_APPLE_HFS => "Apple (HFS/HFS+)",
        FS_GPT => "GPT (protective)",
        FS_EFI => "EFI (boot)",
        FS_LINUX_RAID => "Linux (RAID)",
        _ => STR_UNKNOWN,
    }
}

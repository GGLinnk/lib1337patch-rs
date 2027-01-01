/// Name under which Windows reaches the pipes of a machine.
pub(super) const PIPE_ROOT: &str = "pipe";

/// Suffix of a backup, after the full name of the file.
pub(super) const BACKUP_SUFFIX: &str = ".bak";

/// Bytes written at a time over a file: a patch set within one block is one write.
pub(super) const BLOCK_BYTES: usize = 64 * 1024;

/// What other programs may do with a file held for writing: read it.
#[cfg(windows)]
pub(super) const SHARE_READING: u32 = 0x1;

/// The bits of a Unix mode that are for the owner of a file.
#[cfg(any(unix, test))]
pub(super) const OWNER_BITS: u32 = 0o700;

/// The bits of a Unix mode that are for the other users.
#[cfg(any(unix, test))]
pub(super) const OTHERS_BITS: u32 = 0o007;

/// Places between the bits of the group and those of the others in a Unix mode.
#[cfg(any(unix, test))]
pub(super) const GROUP_SHIFT: u32 = 3;

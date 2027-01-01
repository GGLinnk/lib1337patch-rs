use std::fs::{File, TryLockError};
use std::io;

/// Keeps the other runs off `file` on Unix; on Windows its opening already does.
///
/// Returns why the system refuses the lock, and fails only when another process holds it.
pub(super) fn lock(file: &File) -> io::Result<Option<io::Error>> {
    if cfg!(windows) {
        return Ok(None);
    }
    outcome(file.try_lock())
}

/// Tells a lock another process holds from one the system refuses.
fn outcome(locked: Result<(), TryLockError>) -> io::Result<Option<io::Error>> {
    match locked {
        Ok(()) => Ok(None),
        Err(TryLockError::WouldBlock) => Err(io::ErrorKind::WouldBlock.into()),
        Err(TryLockError::Error(refusal)) => Ok(Some(refusal)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_the_system_refuses_does_not_stop_a_run() {
        // NFS answers so for some descriptors, other file systems for any.
        let refused = TryLockError::Error(io::Error::from(io::ErrorKind::Unsupported));

        assert!(matches!(outcome(Err(refused)), Ok(Some(_))));
        let held = outcome(Err(TryLockError::WouldBlock));
        assert!(held.is_err_and(|error| error.kind() == io::ErrorKind::WouldBlock));
    }
}

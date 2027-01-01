use std::fs::{File, Metadata};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::DestinationError;
use super::constants::BLOCK_BYTES;
use super::lock::lock;

/// A file standing at a destination, held from its reading to the end of its write.
pub(super) struct HeldFile {
    file: File,
    content: Vec<u8>,
    metadata: Metadata,
    /// Why the file could not be opened for writing.
    refusal: Option<io::Error>,
    /// Why the system refuses to lock the file.
    unlocked: Option<io::Error>,
}

impl HeldFile {
    /// Opens the file at `path` for writing, or for reading when that is refused, then reads it.
    pub(super) fn open(path: &Path) -> Result<Self, DestinationError> {
        let unreadable = |source| DestinationError::ReadOriginal {
            path: path.to_owned(),
            source,
        };
        let (mut file, refusal) = match open_to_write(path) {
            Ok(file) => (file, None),
            Err(refusal) => (File::open(path).map_err(unreadable)?, Some(refusal)),
        };
        let unlocked = if refusal.is_none() {
            lock(&file).map_err(|_| DestinationError::Busy {
                path: path.to_owned(),
            })?
        } else {
            None
        };
        let metadata = file.metadata().map_err(unreadable)?;
        let mut content = Vec::new();
        file.read_to_end(&mut content).map_err(unreadable)?;
        Ok(Self {
            file,
            content,
            metadata,
            refusal,
            unlocked,
        })
    }

    pub(super) fn content(&self) -> &[u8] {
        &self.content
    }

    pub(super) fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub(super) fn unlocked(&self) -> Option<&io::Error> {
        self.unlocked.as_ref()
    }

    /// Fails when the file could not be opened for writing.
    pub(super) fn writable(&mut self, path: &Path) -> Result<(), DestinationError> {
        match self.refusal.take() {
            Some(source) => Err(DestinationError::OpenForWriting {
                path: path.to_owned(),
                source,
            }),
            None => Ok(()),
        }
    }

    /// Turns the file into `content`, or puts back what it held.
    pub(super) fn rewrite(
        &self,
        path: &Path,
        content: &[u8],
        backup: Option<&Path>,
    ) -> Result<(), DestinationError> {
        exchange(&mut &self.file, &self.content, content, path, backup)
    }
}

/// Opens a file to read and write it, letting no other program write it meanwhile on Windows.
fn open_to_write(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true).write(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, super::constants::SHARE_READING);
    options.open(path)
}

/// What rewriting a file asks of it, which a test stands in for to make it fail.
trait Rewritable: Read + Write + Seek {
    fn resize(&mut self, length: u64) -> io::Result<()>;
    fn synchronize(&mut self) -> io::Result<()>;
}

impl Rewritable for &File {
    fn resize(&mut self, length: u64) -> io::Result<()> {
        self.set_len(length)
    }

    fn synchronize(&mut self) -> io::Result<()> {
        self.sync_all()
    }
}

/// Turns a file holding `previous` into one holding `content`, or puts `previous` back.
fn exchange(
    file: &mut impl Rewritable,
    previous: &[u8],
    content: &[u8],
    path: &Path,
    backup: Option<&Path>,
) -> Result<(), DestinationError> {
    let Err(source) = turn(file, previous, content) else {
        return Ok(());
    };
    let put_back = turn(file, content, previous);
    let path = path.to_owned();
    let backup = backup.map(Path::to_owned);
    Err(match put_back {
        // What counts is what the file holds: a block never changed cannot fail to be restored.
        Err(put_back) if !holds(file, previous) => DestinationError::Incomplete {
            path,
            backup,
            source,
            put_back,
        },
        _ => DestinationError::PutBack {
            path,
            backup,
            source,
        },
    })
}

/// Whether the file reads back as `content`.
fn holds(file: &mut impl Rewritable, content: &[u8]) -> bool {
    let mut read = Vec::new();
    file.rewind()
        .and_then(|()| file.read_to_end(&mut read))
        .is_ok_and(|_| read == content)
}

/// Writes over a file holding `from` the blocks of `to` that differ, and synchronizes it.
fn turn(file: &mut impl Rewritable, from: &[u8], to: &[u8]) -> io::Result<()> {
    if from.len() != to.len() {
        file.resize(to.len() as u64)?;
    }
    // From the last to the first: a later run finds the other bytes by the headers, written last.
    for (index, block) in to.chunks(BLOCK_BYTES).enumerate().rev() {
        let start = index * BLOCK_BYTES;
        if from.get(start..start + block.len()) != Some(block) {
            file.seek(SeekFrom::Start(start as u64))?;
            file.write_all(block)?;
        }
    }
    file.synchronize()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// A file in memory that records where it is written and fails the writes it is told to.
    struct Recorded {
        content: Cursor<Vec<u8>>,
        written_at: Vec<u64>,
        /// Numbers of the writes that fail, counted from 0.
        failing: Vec<usize>,
        writes: usize,
    }

    impl Recorded {
        fn holding(content: &[u8], failing: &[usize]) -> Self {
            Self {
                content: Cursor::new(content.to_vec()),
                written_at: Vec::new(),
                failing: failing.to_vec(),
                writes: 0,
            }
        }
    }

    impl Write for Recorded {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            if self.failing.contains(&(self.writes - 1)) {
                return Err(io::Error::from(io::ErrorKind::StorageFull));
            }
            self.written_at.push(self.content.position());
            self.content.write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Read for Recorded {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.content.read(buffer)
        }
    }

    impl Seek for Recorded {
        fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
            self.content.seek(position)
        }
    }

    impl Rewritable for Recorded {
        fn resize(&mut self, length: u64) -> io::Result<()> {
            let length = usize::try_from(length).map_err(io::Error::other)?;
            self.content.get_mut().resize(length, 0);
            Ok(())
        }

        fn synchronize(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Three blocks, the last one short, then the same with a byte changed in each.
    fn before_and_after() -> (Vec<u8>, Vec<u8>) {
        let before = vec![0; 2 * BLOCK_BYTES + 100];
        let mut after = before.clone();
        for offset in [1, BLOCK_BYTES + 1, 2 * BLOCK_BYTES + 1] {
            after[offset] = 1;
        }
        (before, after)
    }

    fn exchanged(file: &mut Recorded, before: &[u8], after: &[u8]) -> Result<(), DestinationError> {
        let backup = Path::new("app.exe.bak");
        exchange(file, before, after, Path::new("app.exe"), Some(backup))
    }

    #[test]
    fn writes_the_blocks_that_differ_from_the_last_to_the_first() {
        let (before, after) = before_and_after();
        let mut file = Recorded::holding(&before, &[]);

        exchanged(&mut file, &before, &after).expect("written");

        let block = BLOCK_BYTES as u64;
        assert_eq!(file.written_at, [2 * block, block, 0]);
        assert_eq!(file.content.into_inner(), after);
    }

    #[test]
    fn writes_nothing_where_nothing_differs() {
        let (before, _) = before_and_after();
        let mut after = before.clone();
        after[BLOCK_BYTES] = 1;
        let mut file = Recorded::holding(&before, &[]);

        exchanged(&mut file, &before, &after).expect("written");

        assert_eq!(file.written_at, [BLOCK_BYTES as u64]);
    }

    #[test]
    fn puts_the_previous_content_back_after_a_failure() {
        let (before, mut after) = before_and_after();
        // A longer and a shorter content, so that putting back also restores the size.
        for length in [after.len() + BLOCK_BYTES, BLOCK_BYTES / 2] {
            after.resize(length, 7);
            let mut file = Recorded::holding(&before, &[0]);

            let failed = exchanged(&mut file, &before, &after);

            assert!(matches!(
                failed,
                Err(DestinationError::PutBack {
                    backup: Some(_),
                    ..
                })
            ));
            assert!(file.content.into_inner() == before, "{length}");
        }
    }

    #[test]
    fn says_that_a_file_is_incomplete_when_putting_back_fails_too() {
        let (before, after) = before_and_after();
        // The second write of the new content fails, and the first one of putting back.
        let mut file = Recorded::holding(&before, &[1, 2]);

        let failed = exchanged(&mut file, &before, &after).expect_err("two failures");

        let message = failed.to_string();
        assert!(message.contains("app.exe is incomplete"), "{message}");
        assert!(message.contains("app.exe.bak"), "{message}");
        let without_backup = exchange(
            &mut Recorded::holding(&before, &[1, 2]),
            &before,
            &after,
            Path::new("app.exe"),
            None,
        );
        let message = without_backup.expect_err("two failures").to_string();
        assert!(message.contains("there is no backup of it"), "{message}");
    }

    #[test]
    fn a_block_never_changed_does_not_make_the_file_incomplete() {
        let (before, after) = before_and_after();
        // The first write fails, and so does the one that writes the same block again.
        let mut file = Recorded::holding(&before, &[0, 1]);

        let failed = exchanged(&mut file, &before, &after);

        assert!(
            matches!(failed, Err(DestinationError::PutBack { .. })),
            "{failed:?}"
        );
        assert!(file.content.into_inner() == before);
    }
}

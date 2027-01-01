use super::constants::{GROUP_SHIFT, OTHERS_BITS, OWNER_BITS};

/// Mode of a new Unix file made from files of the `modes` given; without any there is none to keep.
///
/// Its group and the other users get only what both had on every one of those files.
/// No user therefore reads it who could not read them, whatever group it is in.
pub(super) fn granted_mode(modes: impl IntoIterator<Item = u32>) -> Option<u32> {
    let mode = modes.into_iter().reduce(|kept, mode| kept & mode)?;
    let shared = (mode >> GROUP_SHIFT) & mode & OTHERS_BITS;
    Some((mode & OWNER_BITS) | (shared << GROUP_SHIFT) | shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_the_group_and_the_others_only_what_both_had() {
        for (mode, granted) in [
            (0o600, 0o600),
            (0o640, 0o600),
            (0o604, 0o600),
            (0o644, 0o644),
            (0o664, 0o644),
            (0o750, 0o700),
            (0o100_755, 0o755),
        ] {
            assert_eq!(granted_mode([mode]), Some(granted), "{mode:o}");
        }
    }

    #[test]
    fn keeps_only_what_every_source_grants() {
        assert_eq!(granted_mode([0o644, 0o600]), Some(0o600));
        assert_eq!(granted_mode([0o755, 0o646]), Some(0o644));
        assert_eq!(granted_mode([]), None);
    }
}

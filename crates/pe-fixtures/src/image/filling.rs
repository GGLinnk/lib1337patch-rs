use super::constants::PATTERN_PERIOD;

/// Byte the built files hold at `offset`, past their headers.
#[must_use]
pub fn pattern(offset: usize) -> u8 {
    u8::try_from(offset % PATTERN_PERIOD).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_with_its_period() {
        assert_eq!(pattern(1), 1);
        assert_eq!(pattern(PATTERN_PERIOD + 1), 1);
        assert_ne!(pattern(0x200), pattern(0x400));
    }
}

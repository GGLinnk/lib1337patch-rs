use super::constants::RAW_POINTER_GRANULARITY;

/// Range of addresses one section occupies, and the file data behind it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SectionSpan {
    /// First address of the section.
    pub(crate) address: u64,
    /// First address after the section.
    pub(crate) end: u64,
    /// Offset of its data in the file.
    pub(crate) raw_offset: u64,
    /// Size of its data in the file.
    pub(crate) raw_size: u64,
}

/// The four fields of a section header the mapping uses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SectionHeader {
    pub(crate) virtual_address: u32,
    pub(crate) virtual_size: u32,
    pub(crate) raw_pointer: u32,
    pub(crate) raw_size: u32,
}

impl SectionSpan {
    /// The spans of `headers`, sorted by address.
    ///
    /// A span is as long as the larger of its two sizes.
    /// It is cut at the start of the next section and at `image_end`, past which nothing loads.
    pub(crate) fn of(headers: &[SectionHeader], image_end: u64) -> Vec<Self> {
        let mut spans: Vec<Self> = headers
            .iter()
            .map(|header| {
                let address = u64::from(header.virtual_address);
                let raw_pointer = u64::from(header.raw_pointer);
                let raw_size = u64::from(header.raw_size);
                // Exactly zero means no data: the loader reads nothing and fills the section.
                let loaded_size = if raw_pointer == 0 { 0 } else { raw_size };
                Self {
                    address,
                    end: (address + u64::from(header.virtual_size).max(raw_size)).min(image_end),
                    raw_offset: raw_pointer - raw_pointer % RAW_POINTER_GRANULARITY,
                    raw_size: loaded_size,
                }
            })
            .collect();
        spans.sort_by_key(|span| span.address);
        let starts: Vec<u64> = spans.iter().map(|span| span.address).collect();
        for span in &mut spans {
            let next = starts.iter().find(|&&start| start > span.address);
            if let Some(&next) = next {
                span.end = span.end.min(next);
            }
        }
        spans
    }

    /// Whether the section holds `address`.
    pub(crate) const fn contains(&self, address: u64) -> bool {
        self.address <= address && address < self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(virtual_address: u32, virtual_size: u32) -> SectionHeader {
        SectionHeader {
            virtual_address,
            virtual_size,
            raw_pointer: 0x601,
            raw_size: 0x200,
        }
    }

    #[test]
    fn sorts_cuts_and_rounds() {
        let spans = SectionSpan::of(&[header(0x2000, 0x10), header(0x1000, 0x5000)], 0x3000);

        let ranges: Vec<(u64, u64, u64)> = spans
            .iter()
            .map(|span| (span.address, span.end, span.raw_offset))
            .collect();
        assert_eq!(ranges, [(0x1000, 0x2000, 0x600), (0x2000, 0x2200, 0x600)]);
        assert!(spans[0].contains(0x1FFF));
        assert!(!spans[0].contains(0x2000));
    }

    #[test]
    fn stops_at_the_end_of_the_image() {
        let spans = SectionSpan::of(&[header(0x1000, 0x10)], 0x1100);

        assert!(spans[0].contains(0x10FF));
        assert!(!spans[0].contains(0x1100));
    }
}

use super::FileOffset;
use super::constants::FLAT_ALIGNMENT_LIMIT;
use super::error::{ImageError, RelocationTableError, UnmappedAddress};
use super::headers::Headers;
use super::relocations::Relocations;
use super::section_span::SectionSpan;
use crate::{AddressWidth, Rva};

/// How the Windows loader lays a PE file out in memory.
///
/// Converts between the address a patch states and the byte of the file behind it.
#[derive(Debug)]
pub struct ImageLayout {
    width: AddressWidth,
    mapping: Mapping,
    file_length: u64,
    signed: bool,
    relocations: Relocations,
}

/// Rule that turns an address into an offset.
#[derive(Debug)]
enum Mapping {
    /// The whole file is mapped as it is, up to the image size.
    Flat { image_size: u64 },
    /// The headers, then each section at its own address.
    Sections {
        headers_size: u64,
        spans: Vec<SectionSpan>,
    },
}

impl Mapping {
    fn of(headers: &Headers) -> Self {
        let alignment = headers.section_alignment;
        if alignment != 0
            && alignment == headers.file_alignment
            && alignment <= FLAT_ALIGNMENT_LIMIT
        {
            Self::Flat {
                image_size: u64::from(headers.image_bytes),
            }
        } else {
            Self::Sections {
                headers_size: u64::from(headers.header_bytes),
                spans: SectionSpan::of(
                    &headers.sections,
                    u64::from(headers.image_bytes).next_multiple_of(u64::from(alignment.max(1))),
                ),
            }
        }
    }

    /// Offset of the byte at `address`, which may lie past the end of the file.
    fn offset(&self, address: Rva) -> Result<u64, UnmappedAddress> {
        let outside = UnmappedAddress::OutsideImage { address };
        let value = u64::from(u32::try_from(address.get()).map_err(|_| outside)?);
        match self {
            Self::Flat { image_size } => (value < *image_size).then_some(value).ok_or(outside),
            Self::Sections {
                headers_size,
                spans,
            } => {
                if spans.first().is_none_or(|first| value < first.address) {
                    return (value < *headers_size).then_some(value).ok_or(outside);
                }
                let span = spans
                    .iter()
                    .find(|span| span.contains(value))
                    .ok_or(outside)?;
                let distance = value - span.address;
                if distance < span.raw_size {
                    Ok(span.raw_offset + distance)
                } else {
                    Err(UnmappedAddress::ZeroFilled { address })
                }
            }
        }
    }

    /// Addresses that may map to `offset`, the most direct one first.
    fn candidates(&self, offset: u64) -> impl Iterator<Item = u64> {
        let spans = match self {
            Self::Flat { .. } => &[],
            Self::Sections { spans, .. } => spans.as_slice(),
        };
        let in_sections = spans.iter().filter_map(move |span| {
            let distance = offset.checked_sub(span.raw_offset)?;
            (distance < span.raw_size).then_some(span.address + distance)
        });
        std::iter::once(offset).chain(in_sections)
    }
}

impl ImageLayout {
    /// Reads the layout of the PE file held in `image`.
    ///
    /// # Errors
    ///
    /// Returns [`ImageError`] when the bytes are not a 32-bit or 64-bit PE file.
    pub fn parse(image: &[u8]) -> Result<Self, ImageError> {
        let headers = Headers::read(image)?;
        let mut layout = Self {
            width: headers.width,
            mapping: Mapping::of(&headers),
            file_length: image.len() as u64,
            signed: headers.certificate.is_some(),
            relocations: Relocations::default(),
        };
        if let Some((address, size)) = headers.relocations {
            layout.relocations = match layout.read_table(image, address, size) {
                Ok(table) => Relocations::read(table, headers.machine),
                Err(fault) => Relocations::unreadable(fault),
            };
        }
        Ok(layout)
    }

    fn read_table<'image>(
        &self,
        image: &'image [u8],
        address: u32,
        size: u32,
    ) -> Result<&'image [u8], RelocationTableError> {
        let offset = self
            .offset_of(Rva::new(u64::from(address)))
            .map_err(RelocationTableError::Unmapped)?;
        let start = usize::try_from(offset.get()).ok();
        let size = usize::try_from(size).ok();
        start
            .zip(size)
            .and_then(|(start, size)| image.get(start..start.checked_add(size)?))
            .ok_or(RelocationTableError::Truncated)
    }

    /// Width of the addresses of the x64dbg build that debugs this image.
    #[must_use]
    pub const fn address_width(&self) -> AddressWidth {
        self.width
    }

    /// Offset in the file of the byte loaded at `address`.
    ///
    /// # Errors
    ///
    /// Returns the [`UnmappedAddress`] cause when the file holds no byte for the address.
    pub fn offset_of(&self, address: Rva) -> Result<FileOffset, UnmappedAddress> {
        let offset = self.mapping.offset(address)?;
        if offset < self.file_length {
            Ok(FileOffset::new(offset))
        } else {
            Err(UnmappedAddress::PastEndOfFile {
                address,
                offset: FileOffset::new(offset),
                length: self.file_length,
            })
        }
    }

    /// Address the byte at `offset` is loaded at, when it is loaded.
    #[must_use]
    pub fn address_of(&self, offset: FileOffset) -> Option<Rva> {
        self.mapping
            .candidates(offset.get())
            .map(Rva::new)
            .find(|&address| self.offset_of(address) == Ok(offset))
    }

    /// Whether the file carries a signature, which any change to it invalidates.
    #[must_use]
    pub const fn is_signed(&self) -> bool {
        self.signed
    }

    /// Whether the loader rewrites the byte at `address` when it moves the module.
    #[must_use]
    pub fn is_relocated(&self, address: Rva) -> bool {
        self.relocations.covers(address.get())
    }

    /// Why [`Self::is_relocated`] may miss some addresses, when it does.
    #[must_use]
    pub const fn relocation_fault(&self) -> Option<&RelocationTableError> {
        self.relocations.fault()
    }
}

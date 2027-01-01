//! Reading of the PE headers, the only place that knows the parser.

use object::LittleEndian as LE;
use object::pe;
use object::read::pe::{ImageNtHeaders, ImageOptionalHeader, optional_header_magic};

use super::error::ImageError;
use super::section_span::SectionHeader;
use crate::AddressWidth;

/// What the headers of an image say about its mapping.
pub(crate) struct Headers {
    pub(crate) width: AddressWidth,
    pub(crate) machine: pe::Machine,
    pub(crate) section_alignment: u32,
    pub(crate) file_alignment: u32,
    pub(crate) header_bytes: u32,
    pub(crate) image_bytes: u32,
    pub(crate) sections: Vec<SectionHeader>,
    /// File offset and size of the certificate table.
    pub(crate) certificate: Option<(u32, u32)>,
    /// Address and size of the base relocation table.
    pub(crate) relocations: Option<(u32, u32)>,
}

impl Headers {
    pub(crate) fn read(image: &[u8]) -> Result<Self, ImageError> {
        let magic =
            optional_header_magic(image).map_err(|source| ImageError::NotPe(Box::new(source)))?;
        match magic {
            pe::IMAGE_NT_OPTIONAL_HDR32_MAGIC => {
                Self::of::<pe::ImageNtHeaders32>(image, AddressWidth::Bits32)
            }
            pe::IMAGE_NT_OPTIONAL_HDR64_MAGIC => {
                Self::of::<pe::ImageNtHeaders64>(image, AddressWidth::Bits64)
            }
            magic => Err(ImageError::UnsupportedKind { magic }),
        }
    }

    fn of<NtHeaders: ImageNtHeaders>(
        image: &[u8],
        width: AddressWidth,
    ) -> Result<Self, ImageError> {
        let malformed =
            |source: object::read::Error| ImageError::MalformedHeaders(Box::new(source));
        let dos_header = pe::ImageDosHeader::parse(image).map_err(malformed)?;
        let mut offset = u64::from(dos_header.nt_headers_offset());
        let (nt_headers, directories) = NtHeaders::parse(image, &mut offset).map_err(malformed)?;
        let sections = nt_headers.sections(image, offset).map_err(malformed)?;
        let optional = nt_headers.optional_header();
        let directory = |index| {
            directories
                .get(index)
                .map(|entry| (entry.virtual_address.get(LE), entry.size.get(LE)))
                .filter(|&(_, size)| size != 0)
        };
        Ok(Self {
            width,
            machine: nt_headers.file_header().machine.get(LE),
            section_alignment: optional.section_alignment(),
            file_alignment: optional.file_alignment(),
            header_bytes: optional.size_of_headers(),
            image_bytes: optional.size_of_image(),
            sections: sections
                .iter()
                .map(|section| SectionHeader {
                    virtual_address: section.virtual_address.get(LE),
                    virtual_size: section.virtual_size.get(LE),
                    raw_pointer: section.pointer_to_raw_data.get(LE),
                    raw_size: section.size_of_raw_data.get(LE),
                })
                .collect(),
            certificate: directory(pe::IMAGE_DIRECTORY_ENTRY_SECURITY),
            relocations: directory(pe::IMAGE_DIRECTORY_ENTRY_BASERELOC),
        })
    }
}

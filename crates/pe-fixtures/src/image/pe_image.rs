use super::constants::{
    CERTIFICATE_DIRECTORY, DEFAULT_FILE_ALIGNMENT, DEFAULT_HEADERS_SIZE, DEFAULT_SECTION_ALIGNMENT,
    DIRECTORY_COUNT, DIRECTORY_SIZE, FILE_ALIGNMENT_OFFSET, FILE_HEADER_SIZE, HEADERS_SIZE_OFFSET,
    IMAGE_SIZE_OFFSET, NT_HEADERS_OFFSET, NT_HEADERS_POINTER_OFFSET, NT_SIGNATURE_SIZE,
    OPTIONAL_HEADER_SIZE_OFFSET, RELOCATION_DIRECTORY, SECTION_ALIGNMENT_OFFSET,
    SECTION_COUNT_OFFSET, SECTION_HEADER_SIZE, SECTION_VIRTUAL_SIZE_OFFSET,
};
use super::{ImageKind, Section, pattern};

/// Builder of the bytes of a PE file.
///
/// The file is as long as its headers and the data of its sections, unless told otherwise.
#[derive(Debug, Clone)]
pub struct PeImage {
    kind: ImageKind,
    section_alignment: u32,
    file_alignment: u32,
    headers_size: u32,
    image_size: Option<u32>,
    sections: Vec<Section>,
    directories: Vec<(usize, u32, u32)>,
    writes: Vec<(usize, Vec<u8>)>,
    length: Option<usize>,
}

impl PeImage {
    /// An image with no section.
    #[must_use]
    pub const fn new(kind: ImageKind) -> Self {
        Self {
            kind,
            section_alignment: DEFAULT_SECTION_ALIGNMENT,
            file_alignment: DEFAULT_FILE_ALIGNMENT,
            headers_size: DEFAULT_HEADERS_SIZE,
            image_size: None,
            sections: Vec::new(),
            directories: Vec::new(),
            writes: Vec::new(),
            length: None,
        }
    }

    /// Adds a section header.
    #[must_use]
    pub fn section(mut self, section: Section) -> Self {
        self.sections.push(section);
        self
    }

    /// Sets the alignment of sections in memory.
    #[must_use]
    pub const fn section_alignment(mut self, alignment: u32) -> Self {
        self.section_alignment = alignment;
        self
    }

    /// Sets the alignment of sections in the file.
    #[must_use]
    pub const fn file_alignment(mut self, alignment: u32) -> Self {
        self.file_alignment = alignment;
        self
    }

    /// Sets the declared size of the headers.
    #[must_use]
    pub const fn headers_size(mut self, size: u32) -> Self {
        self.headers_size = size;
        self
    }

    /// Declares the size of the loaded image, computed from the sections otherwise.
    #[must_use]
    pub const fn image_size(mut self, size: u32) -> Self {
        self.image_size = Some(size);
        self
    }

    /// Declares a certificate table of `size` bytes at the file offset `offset`.
    #[must_use]
    pub fn certificate(mut self, offset: u32, size: u32) -> Self {
        self.directories.push((CERTIFICATE_DIRECTORY, offset, size));
        self
    }

    /// Declares the base relocation table of `size` bytes at the relative address `address`.
    #[must_use]
    pub fn relocation_directory(mut self, address: u32, size: u32) -> Self {
        self.directories.push((RELOCATION_DIRECTORY, address, size));
        self
    }

    /// Writes `bytes` at the file offset `offset`, over the headers or the filling.
    #[must_use]
    pub fn bytes_at(mut self, offset: usize, bytes: &[u8]) -> Self {
        self.writes.push((offset, bytes.to_vec()));
        self
    }

    /// Cuts or extends the file to `length` bytes.
    #[must_use]
    pub const fn length(mut self, length: usize) -> Self {
        self.length = Some(length);
        self
    }

    /// The bytes of the file.
    #[must_use]
    pub fn build(&self) -> Vec<u8> {
        let headers = to_usize(self.headers_size);
        let data_end = self
            .sections
            .iter()
            .map(|section| to_usize(section.raw_pointer) + to_usize(section.raw_size))
            .fold(headers, usize::max);
        let length = self.length.unwrap_or(data_end);
        let mut file: Vec<u8> = (0..length)
            .map(|offset| if offset < headers { 0 } else { pattern(offset) })
            .collect();
        self.write_headers(&mut file);
        for (offset, bytes) in &self.writes {
            put(&mut file, *offset, bytes);
        }
        file
    }

    fn declared_image_size(&self) -> u32 {
        if let Some(size) = self.image_size {
            return size;
        }
        self.sections
            .iter()
            .map(|section| section.virtual_address + section.virtual_size.max(section.raw_size))
            .fold(self.headers_size, u32::max)
            .next_multiple_of(self.section_alignment.max(1))
    }

    fn write_headers(&self, file: &mut [u8]) {
        let file_header = NT_HEADERS_OFFSET + NT_SIGNATURE_SIZE;
        let optional_header = file_header + FILE_HEADER_SIZE;
        let directories = optional_header + self.kind.directory_count_offset() + size_of::<u32>();
        let section_table = directories + to_usize(DIRECTORY_COUNT) * DIRECTORY_SIZE;
        let section_count = u16::try_from(self.sections.len()).unwrap_or(u16::MAX);
        let optional_size = u16::try_from(section_table - optional_header).unwrap_or(u16::MAX);
        let nt_headers = u32::try_from(NT_HEADERS_OFFSET).unwrap_or(u32::MAX);

        put(file, 0, b"MZ");
        put(file, NT_HEADERS_POINTER_OFFSET, &nt_headers.to_le_bytes());
        put(file, NT_HEADERS_OFFSET, b"PE\0\0");
        for (offset, value) in [
            (file_header, self.kind.machine()),
            (file_header + SECTION_COUNT_OFFSET, section_count),
            (file_header + OPTIONAL_HEADER_SIZE_OFFSET, optional_size),
            (optional_header, self.kind.magic()),
        ] {
            put(file, offset, &value.to_le_bytes());
        }
        for (offset, value) in [
            (SECTION_ALIGNMENT_OFFSET, self.section_alignment),
            (FILE_ALIGNMENT_OFFSET, self.file_alignment),
            (IMAGE_SIZE_OFFSET, self.declared_image_size()),
            (HEADERS_SIZE_OFFSET, self.headers_size),
            (self.kind.directory_count_offset(), DIRECTORY_COUNT),
        ] {
            put(file, optional_header + offset, &value.to_le_bytes());
        }
        for &(index, address, size) in &self.directories {
            let entry = directories + index * DIRECTORY_SIZE;
            put(file, entry, &address.to_le_bytes());
            put(file, entry + size_of::<u32>(), &size.to_le_bytes());
        }
        for (index, section) in self.sections.iter().enumerate() {
            let fields = [
                section.virtual_size,
                section.virtual_address,
                section.raw_size,
                section.raw_pointer,
            ];
            let start = section_table + index * SECTION_HEADER_SIZE + SECTION_VIRTUAL_SIZE_OFFSET;
            for (position, value) in fields.iter().enumerate() {
                put(
                    file,
                    start + position * size_of::<u32>(),
                    &value.to_le_bytes(),
                );
            }
        }
    }
}

/// Copies `bytes` at `offset`, keeping only what fits the file.
fn put(file: &mut [u8], offset: usize, bytes: &[u8]) {
    for (slot, byte) in file.iter_mut().skip(offset).zip(bytes) {
        *slot = *byte;
    }
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_headers_then_patterned_section_data() {
        let file = PeImage::new(ImageKind::Pe32)
            .section(Section::at(0x1000).raw_pointer(0x400).raw_size(0x200))
            .build();

        assert_eq!(file.len(), 0x600);
        assert_eq!(&file[..2], b"MZ");
        assert_eq!(file[0x400], pattern(0x400));
    }

    #[test]
    fn a_shorter_length_cuts_the_file() {
        let file = PeImage::new(ImageKind::Pe32Plus).length(0x90).build();

        assert_eq!(file.len(), 0x90);
    }
}

//! What the reader accepts and what it refuses, with the kind and the line of each refusal.

#![cfg(test)]

use std::io::{self, Read};

use lib1337patch::{
    ByteField, BytePatch, DEFAULT_LINE_LIMIT, ModuleNameError, ParseError, ParseErrorKind,
    PatchFile, ReadError, Rva,
};
use proptest::collection::vec;
use proptest::prelude::*;

fn patch(address: u64, original: u8, replacement: u8) -> BytePatch {
    BytePatch::at(Rva::new(address))
        .original(original)
        .replacement(replacement)
}

/// Names and patches of each section.
fn sections(text: &str) -> Vec<(String, Vec<BytePatch>)> {
    text.parse::<PatchFile>()
        .expect("accepted text")
        .modules()
        .iter()
        .map(|module| (module.name().to_string(), module.patches().to_vec()))
        .collect()
}

fn refusal(text: &str) -> (usize, ParseErrorKind) {
    match text.parse::<PatchFile>() {
        Err(ParseError::Line { line, kind }) => (line, kind),
        other => panic!("expected a refused line, got {other:?}"),
    }
}

#[test]
fn reads_the_export_of_each_x64dbg_build_with_either_line_end() {
    let exports = [
        (">app.exe\n00001000:74->EB\n00001004:05->00", 0x1000),
        (
            ">app.exe\n0000000140001000:74->EB\n0000000140001004:05->00",
            0x1_4000_1000,
        ),
    ];

    for (export, base) in exports {
        for text in [export.to_owned(), export.replace('\n', "\r\n")] {
            assert_eq!(
                sections(&text),
                [(
                    "app.exe".to_owned(),
                    vec![patch(base, 0x74, 0xEB), patch(base + 4, 0x05, 0x00)]
                )],
                "{text:?}"
            );
        }
    }
}

#[test]
fn reads_an_export_of_several_modules() {
    let text = ">app.exe\r\n00001000:74->EB\r\n>my library.dll\r\n00002000:75->90";

    assert_eq!(
        sections(text),
        [
            ("app.exe".to_owned(), vec![patch(0x1000, 0x74, 0xEB)]),
            ("my library.dll".to_owned(), vec![patch(0x2000, 0x75, 0x90)]),
        ]
    );
}

#[test]
fn accepts_empty_lines_and_a_byte_order_mark() {
    let text = "\u{FEFF}\n>app.exe\n\n00001000:74->EB\n\r\n\n";

    assert_eq!(
        sections(text),
        [("app.exe".to_owned(), vec![patch(0x1000, 0x74, 0xEB)])]
    );
}

#[test]
fn accepts_any_digit_count_lower_case_spaces_and_hexadecimal_prefixes() {
    let text = ">a\n1:a->f\n0x00000000000000000002:0x000a->0X0F\n  00 00 30 00 : 7 4 -> e b  \n";

    assert_eq!(
        sections(text),
        [(
            "a".to_owned(),
            vec![
                patch(1, 0x0A, 0x0F),
                patch(2, 0x0A, 0x0F),
                patch(0x3000, 0x74, 0xEB)
            ]
        )]
    );
}

#[test]
fn accepts_blank_lines_and_blanks_before_a_module_line() {
    let text = "   \n\t\n  \t>app.exe\n \t \n00001000:74->EB\n";

    assert_eq!(
        sections(text),
        [("app.exe".to_owned(), vec![patch(0x1000, 0x74, 0xEB)])]
    );
}

#[test]
fn trims_the_blanks_after_a_module_name_and_keeps_those_before_it() {
    assert_eq!(
        sections("> app.exe \t \n"),
        [(" app.exe".to_owned(), vec![])]
    );
}

#[test]
fn accepts_a_module_with_no_patch() {
    assert_eq!(
        sections(">empty.dll\n>app.exe\n10:00->01\n"),
        [
            ("empty.dll".to_owned(), vec![]),
            ("app.exe".to_owned(), vec![patch(0x10, 0, 1)]),
        ]
    );
}

#[test]
fn refuses_a_patch_before_any_module() {
    assert_eq!(
        refusal("\n00001000:74->EB\n>app.exe\n"),
        (2, ParseErrorKind::PatchBeforeModule)
    );
}

#[test]
fn refuses_each_unusable_module_name() {
    let over_long = format!(">a\n>{}\n", "b".repeat(256));

    assert_eq!(
        refusal(">a\n>\n"),
        (2, ParseErrorKind::InvalidModuleName(ModuleNameError::Empty))
    );
    assert_eq!(
        refusal(">  \t\n"),
        (1, ParseErrorKind::InvalidModuleName(ModuleNameError::Empty))
    );
    assert_eq!(
        refusal(&over_long),
        (
            2,
            ParseErrorKind::InvalidModuleName(ModuleNameError::TooLong { length: 256 })
        )
    );
    assert_eq!(
        refusal(">a\u{1}b\n"),
        (
            1,
            ParseErrorKind::InvalidModuleName(ModuleNameError::ControlCharacter {
                character: '\u{1}'
            })
        )
    );
}

#[test]
fn refuses_a_byte_above_ff() {
    for (line, expected) in [
        ("10:100->00", ByteField::Original),
        ("10:00->100", ByteField::Replacement),
    ] {
        let (number, kind) = refusal(&format!(">a\n{line}\n"));

        assert_eq!(number, 2, "{line}");
        assert!(
            matches!(kind, ParseErrorKind::ByteOverflow { field, .. } if field == expected),
            "{line}: {kind:?}"
        );
    }
}

#[test]
fn refuses_an_address_above_64_bits() {
    let (number, kind) = refusal(">a\n10000000000000000:00->01\n");

    assert_eq!(number, 2);
    assert!(
        matches!(kind, ParseErrorKind::AddressOverflow(_)),
        "{kind:?}"
    );
}

#[test]
fn refuses_a_sign() {
    assert_eq!(
        refusal(">a\n-10:00->01\n"),
        (2, ParseErrorKind::InvalidAddress)
    );
    assert_eq!(
        refusal(">a\n+10:00->01\n"),
        (2, ParseErrorKind::InvalidAddress)
    );
    assert_eq!(
        refusal(">a\n10:+0->01\n"),
        (
            2,
            ParseErrorKind::InvalidByte {
                field: ByteField::Original
            }
        )
    );
}

#[test]
fn refuses_text_after_the_second_byte() {
    for line in ["10:00->3Z", "10:00->01;", "10:00->01->02", "10:00->01,02"] {
        assert_eq!(
            refusal(&format!(">a\n{line}\n")),
            (2, ParseErrorKind::TrailingText),
            "{line}"
        );
    }
}

#[test]
fn refuses_each_malformed_patch_line_with_its_own_kind() {
    let original = ParseErrorKind::InvalidByte {
        field: ByteField::Original,
    };
    let replacement = ParseErrorKind::InvalidByte {
        field: ByteField::Replacement,
    };
    let lines = [
        ("001000 74->EB", ParseErrorKind::MissingColon),
        ("1000:74EB", ParseErrorKind::MissingArrow),
        ("1000:74-EB", ParseErrorKind::MissingArrow),
        (":74->EB", ParseErrorKind::InvalidAddress),
        ("10G0:74->EB", ParseErrorKind::InvalidAddress),
        ("0x:74->EB", ParseErrorKind::InvalidAddress),
        ("1000:->EB", original.clone()),
        ("1000:7Z->EB", original),
        ("1000:74->", replacement.clone()),
        ("1000:74->ZA", replacement),
    ];

    for (line, kind) in lines {
        assert_eq!(refusal(&format!(">a\n{line}\n")), (2, kind), "{line}");
    }
}

#[test]
fn a_multi_byte_character_in_a_line_is_an_error_and_no_panic() {
    assert_eq!(
        refusal(">a\n000000000000000\u{e9}:13->37\n"),
        (2, ParseErrorKind::InvalidAddress)
    );
}

#[test]
fn a_text_without_a_module_line_is_refused_as_a_whole() {
    for text in ["", "\n\n", "  \r\n", "\u{FEFF}"] {
        assert_eq!(
            text.parse::<PatchFile>(),
            Err(ParseError::NoModule),
            "{text:?}"
        );
    }
}

#[test]
fn a_source_of_bytes_reads_as_its_text() {
    let text = "\u{FEFF}>app.exe\r\n00001000:74->EB\r\n";

    let read = PatchFile::from_reader(text.as_bytes()).expect("accepted text");

    assert_eq!(Ok(read), text.parse());
}

#[test]
fn refuses_a_line_that_is_not_utf_8() {
    let bytes = b">app.exe\n00001000:74->EB\n>caf\xE9.dll\n";

    let refused = PatchFile::from_reader(bytes.as_slice());

    assert!(
        matches!(refused, Err(ReadError::InvalidUtf8 { line: 3, .. })),
        "{refused:?}"
    );
}

#[test]
fn reports_the_line_of_a_malformed_line_of_a_source() {
    let refused = PatchFile::from_reader(b">a\n\n10:00\n".as_slice());

    assert!(
        matches!(
            refused,
            Err(ReadError::Parse(ParseError::Line {
                line: 3,
                kind: ParseErrorKind::MissingArrow
            }))
        ),
        "{refused:?}"
    );
}

#[test]
fn reports_a_failing_source_as_an_input_failure() {
    struct Failing;

    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        }
    }

    let refused = PatchFile::from_reader(Failing);

    assert!(
        matches!(
            &refused,
            Err(ReadError::Input(source)) if source.kind() == io::ErrorKind::PermissionDenied
        ),
        "{refused:?}"
    );
}

/// A patch line of `length` bytes, padded with leading zeros.
fn padded_line(length: usize) -> String {
    let bytes = "1:00->01";
    format!("{}{bytes}", "0".repeat(length - bytes.len()))
}

#[test]
fn accepts_a_line_of_the_limit_and_refuses_one_byte_more() {
    let at_limit = format!("\u{FEFF}>a\r\n{}\r\n", padded_line(DEFAULT_LINE_LIMIT));
    let over = format!(">a\n{}\n", padded_line(DEFAULT_LINE_LIMIT + 1));

    assert!(PatchFile::from_reader(at_limit.as_bytes()).is_ok());
    let refused = PatchFile::from_reader(over.as_bytes());
    assert!(
        matches!(
            refused,
            Err(ReadError::Parse(ParseError::Line {
                line: 2,
                kind: ParseErrorKind::LineTooLong {
                    limit: DEFAULT_LINE_LIMIT
                }
            }))
        ),
        "{refused:?}"
    );
}

#[test]
fn reads_a_longer_line_when_told_to() {
    let long = format!(">a\n{}\n", padded_line(DEFAULT_LINE_LIMIT * 2));

    for limit in [DEFAULT_LINE_LIMIT * 2, usize::MAX] {
        assert!(PatchFile::from_reader_with_line_limit(long.as_bytes(), limit).is_ok());
    }
    assert!(PatchFile::from_reader_with_line_limit(long.as_bytes(), 2).is_err());
}

/// Digits without a line end, up to `left` bytes.
struct Endless {
    left: usize,
    served: usize,
}

impl Read for Endless {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = buffer.len().min(self.left);
        for byte in buffer.iter_mut().take(count) {
            *byte = b'0';
        }
        self.left -= count;
        self.served += count;
        Ok(count)
    }
}

#[test]
fn stops_reading_a_source_whose_line_never_ends() {
    let mut source = Endless {
        left: 10 << 20,
        served: 0,
    };

    let refused = PatchFile::from_reader(&mut source);

    assert!(refused.is_err());
    assert!(source.served < 64 << 10, "{} bytes read", source.served);
}

/// Fragments that lead the reader into each of its branches.
fn fragment() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(">".to_owned()),
        Just(":".to_owned()),
        Just("->".to_owned()),
        Just("\n".to_owned()),
        Just("\r\n".to_owned()),
        Just(" ".to_owned()),
        Just("0x".to_owned()),
        Just("\u{FEFF}".to_owned()),
        Just("\u{e9}".to_owned()),
        "[0-9a-fA-FzZ+-]{1,20}",
        any::<char>().prop_map(String::from),
    ]
}

proptest! {
    #[test]
    fn any_bytes_give_a_file_or_an_error(bytes in vec(any::<u8>(), 0..512)) {
        let _ = PatchFile::from_reader(bytes.as_slice());
    }

    #[test]
    fn any_near_miss_of_the_format_gives_a_file_or_an_error(
        fragments in vec(fragment(), 0..64)
    ) {
        let text = fragments.concat();

        let from_text = text.parse::<PatchFile>();
        let from_source = PatchFile::from_reader(text.as_bytes());

        match (from_text, from_source) {
            (Ok(left), Ok(right)) => prop_assert_eq!(left, right),
            (Err(left), Err(ReadError::Parse(right))) => prop_assert_eq!(left, right),
            (left, right) => prop_assert!(false, "{:?} against {:?}", left, right),
        }
    }
}

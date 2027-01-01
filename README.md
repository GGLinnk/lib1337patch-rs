# lib1337patch and patch1337

Read, check, apply and make the `.1337` patch files of [x64dbg](https://x64dbg.com/), without a debugger.

- `patch1337` is the command-line tool.
- `lib1337patch` is the Rust library behind it.

## The format

A `.1337` file lists, module by module, the bytes to replace.

```text
>app.exe
0000000000001000:74->EB
0000000000001004:05->00
```

- A `>` line names a module.
- A patch line holds an address, the original byte and the replacement byte, all in hexadecimal.
- The address is relative to the base of the module, never an offset in the file on disk.

## The tool

### Install

From a clone of this repository:

```sh
cargo install --path apps/patch1337
```

### Use

Make a patch file from a binary and its modified copy:

```sh
patch1337 create app.original.exe app.modified.exe --module app.exe --output app.1337
```

Read it, then ask whether it applies to a binary, without writing anything:

```sh
patch1337 show app.1337
patch1337 check app.1337 app.exe
```

Patch the binary, then restore it from the same patch file:

```sh
patch1337 apply app.1337 app.exe
patch1337 revert app.1337 app.exe
```

Rewrite a patch file for the 32-bit x64dbg:

```sh
patch1337 format app.1337 --address-width 32
```

### Commands

| Command  | Arguments               | Options                                                                    |
| -------- | ----------------------- | -------------------------------------------------------------------------- |
| `show`   | `PATCH_FILE`            |                                                                            |
| `check`  | `PATCH_FILE BINARY`     | `--module`                                                                 |
| `apply`  | `PATCH_FILE BINARY`     | `--module`, `--output`, `--if-exists`, `--on-mismatch`, `--on-unmapped`    |
| `revert` | `PATCH_FILE BINARY`     | `--module`, `--output`, `--if-exists`, `--on-mismatch`, `--on-unmapped`    |
| `create` | `ORIGINAL MODIFIED`     | `--module`, `--output`, `--if-exists`, `--on-unmapped`                     |
| `format` | `PATCH_FILE`            | `--address-width`, `--output`, `--if-exists`                               |

| Option            | Values, the default first        | Meaning                                                          |
| ----------------- | -------------------------------- | ---------------------------------------------------------------- |
| `--module`        | a module name                    | Section of the patch file to use, or name to write with `create` |
| `--output`        | a path                           | File to write                                                    |
| `--if-exists`     | `backup`, `overwrite`, `refuse`  | What to do with a destination that holds another content         |
| `--on-mismatch`   | `refuse`, `skip`, `overwrite`    | What to do with a byte that is not the expected one              |
| `--on-unmapped`   | `refuse`, `skip`                 | What to do with a change that no byte or no address can take     |
| `--address-width` | `64`, `32`                       | Bits of the written addresses                                    |

Without `--output`, `apply` and `revert` write the binary itself, while `create` and `format` write to standard output.

Every argument, positional ones included, can also come from `PATCH1337_` followed by its name in upper case.  
The command line wins over the variable.

```sh
PATCH1337_ON_MISMATCH=skip patch1337 apply app.1337 app.exe
```

### Choice of the module

1. The sections `--module` names.
2. Otherwise the sections named after the binary, with or without its extension, ignoring the case of ASCII letters.
3. Otherwise the only module of the file, with a warning that gives both names.
4. Otherwise nothing: the error lists the modules.

### What protects your files

- Every patch is evaluated before anything is written, and nothing is reported as written before it is.
- One refused patch keeps the whole file from being written.
- A patch already present is reported and left as it is, so applying again changes nothing after a run that passed over no refusal.
- A file that exists is written in place, and keeps its rights, owner, alternate data streams, attributes and other names.
- Its other hard links are the same file, so they change with it.
- Before the first byte changes, its content is copied to `NAME.bak`, then `NAME.bak.1` and onward, and synchronized.
- An existing backup is never replaced, and a whole backup is never removed by the tool.
- `--if-exists overwrite` keeps no copy.
- A write that fails puts the previous content back.
  When that fails too, the error says that the file is incomplete and where its previous content is.
- The destination is opened before anything else is read, and held until it is written.
- On Windows no other program can write, rename or delete it meanwhile.
- On Unix a lock keeps the other runs of the tool off it, and the run warns where the system refuses one.
- A symbolic link is followed to the file it designates, and the backup stands beside the link.
- A destination that is not a regular file, such as a folder, a device or a pipe, is refused.
- A file that cannot be opened for writing, such as a read-only file or a running program, is left as it is, with no backup.
- A new file is created only where the name is free.
- On Unix, a new file and a backup take the permission bits of the files they are made from, narrowed by your mask.
- Their group and the other users get only what both the group and the other users had on those files.
- So a file its group may read, and other users may not, gets a copy that only its owner can read.

`--on-mismatch overwrite` loses the byte it writes over, which `revert` cannot restore.
Only the backup can.

### When a run is killed

- A run killed while it writes can leave the file partly patched, and its backup holds the content before the run.
- Running the same `apply` again finishes it, and `revert` gives back the original bytes.
  This holds when no refusal was passed over, and when two patches of one byte follow each other.
- A patch that edits the section table is the exception once all of it is written: only the backup goes back then.
- To go back by hand, copy the backup over the file.
- A second run backs up the partly patched file under the next name: take the oldest backup made for that change.
- A run killed while it copies can leave an incomplete backup or new file, and the original is then untouched.
- With `--if-exists overwrite` there is no copy, so a killed `format` onto its own patch file can damage it.
- Nothing is promised after a power failure.

### Exit codes

| Code | Meaning                                                                          |
| ---- | -------------------------------------------------------------------------------- |
| 0    | Done, or nothing to do. For `check`, every patch is applicable or present        |
| 1    | A file cannot be read, parsed or written                                         |
| 2    | Wrong usage                                                                      |
| 3    | At least one patch or difference is refused, and nothing was written             |

Results go to standard output.  
The version, warnings and errors go to standard error.

## The library

Add `lib1337patch` to the dependencies of your crate.  
It reads and writes patch files with no other feature, and its `pe` feature maps, patches and compares PE files.

```rust,no_run
use std::fs;

use lib1337patch::{
    MismatchPolicy, ModuleNameMatch, PatchDirection, PatchEffect, PatchFile, patch_image,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file: PatchFile = fs::read_to_string("app.1337")?.parse()?;
    let patches: Vec<_> = file
        .modules()
        .iter()
        .filter(|module| module.name().match_file_name("app.exe") != ModuleNameMatch::NoMatch)
        .flat_map(|module| module.patches())
        .copied()
        .collect();

    let mut image = fs::read("app.exe")?;
    let outcomes = patch_image(
        &mut image,
        &patches,
        PatchDirection::Apply,
        MismatchPolicy::Refuse,
    )?;
    for outcome in &outcomes {
        if let PatchEffect::Refused(refusal) = outcome.effect() {
            return Err(refusal.into());
        }
    }
    fs::write("app.patched.exe", image)?;
    Ok(())
}
```

## Reading rules

The library accepts whatever has one certain meaning, and refuses what it would have to guess.  
The first malformed line refuses the whole file and gives its number, because a partial patch set is not safe.

| Input                                                      | x64dbg            | This library |
| ---------------------------------------------------------- | ----------------- | ------------ |
| LF or CRLF, empty line, UTF-8 byte order mark              | accepts           | accepts      |
| Any digit count, lower case, spaces in a patch line, `0x`  | accepts           | accepts      |
| Line of blanks only, blanks before `>`                     | refuses           | accepts      |
| Blanks after a module name                                 | module not found  | trims them   |
| Patch before any module                                    | skips silently    | refuses      |
| Empty or over-long module name                             | skips, or fails   | refuses      |
| Byte above `FF`                                            | keeps 8 bits      | refuses      |
| Address above 64 bits, sign                                | converts          | refuses      |
| Text after the second byte                                 | ignores           | refuses      |
| Module with no patch                                       | accepts           | accepts      |
| Text that is not UTF-8                                     | replaces them     | refuses      |

The library writes upper-case digits, one `>module` line per section, line feeds and a final line feed.  
An address that does not fit 32 bits is refused in the 32-bit form, because a 32-bit x64dbg would wrap it.

Read from a stream, the library also refuses a line over 4096 bytes, to bound the memory the stream can claim.  
`PatchFile::from_reader_with_line_limit` sets another bound, and the tool sets none for the file you name.

## Limits

- Only PE files are patched.
- An address the loader fills with zeros, or outside the image, has no byte in the file.
- A patch that edits the section table changes the mapping, so a later run reads the patched table.
- A signature is no longer valid after a patch, and no checksum is repaired.
- On Unix, nothing keeps another program from writing, renaming or deleting the file during a run.
- On Unix, a program running through Wine sees its file change under it.
- On Windows, a backup takes the rights of its folder and has no alternate data stream.
- A binary is read whole into memory.

## Changes since 0.2

The public API is new.

| 0.2                                                      | Now                                              |
| -------------------------------------------------------- | ------------------------------------------------ |
| `F1337Patch`, one module                                 | `PatchFile`, a list of `ModulePatches`           |
| `HexPatch`                                               | `BytePatch`, at an `Rva`                         |
| `PatchFileError`                                         | `ParseError`, `ReadError`, `WriteError`          |
| `F1337Patch::from_patchfile`, `from_bufreader`           | `str::parse`, `PatchFile::from_reader`           |
| `F1337Patch::new`, `add_patch`                           | `ModulePatches::new`, `push`, `PatchFile::new`   |
| `check_patch_line_format`, `get_hex_patch_from_line`     | Part of the reading                              |

The reading follows the rules above instead of demanding lines of exactly 23 bytes.  
Writing, PE patching, comparison and the command-line tool are new.

## Contributing

[Fork](https://github.com/GGLinnk/lib1337patch-rs/fork), edit, commit and open a [pull request](https://github.com/GGLinnk/lib1337patch-rs/compare).

For a problem or a suggestion, open an [issue](https://github.com/GGLinnk/lib1337patch-rs/issues).

Versions follow [Semantic Versioning](https://semver.org/).

## License

MIT, see the `LICENSE` file.

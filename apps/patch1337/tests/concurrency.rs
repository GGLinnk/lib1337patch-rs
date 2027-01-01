//! Runs of the tool on one binary at the same moment.

#![cfg(test)]

mod common;

use std::path::Path;
use std::process::Stdio;

use common::{CODE, CODE_OFFSET, Folder, built, image, line};

/// Runs started together, each with a patch of its own byte.
const RUNS: usize = 8;

/// Times the runs are started, since how they overlap is left to chance.
const TRIALS: usize = 10;

#[test]
fn a_run_that_succeeds_never_loses_its_patch_to_another() {
    let folder = Folder::new();
    for run in 0..RUNS {
        let patch = format!(">app.exe\n{}", line(run, !built(run)));
        folder.write(&format!("{run}.1337"), patch);
    }

    let absolute = folder.path("app.exe");
    let spellings = [
        None,
        Some(Path::new("app.exe")),
        Some(Path::new("./app.exe")),
        Some(absolute.as_path()),
    ];

    for trial in 0..TRIALS {
        folder.write("app.exe", image().build());
        let runs: Vec<_> = (0..RUNS)
            .map(|run| {
                let mut command = folder.process();
                command.args(["apply", &format!("{run}.1337"), "app.exe"]);
                if let Some(output) = spellings[(trial + run) % spellings.len()] {
                    command.arg("--output").arg(output);
                }
                command
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .spawn()
                    .expect("a started run")
            })
            .collect();
        let ended: Vec<_> = runs
            .into_iter()
            .map(|run| run.wait_with_output().expect("an ended run"))
            .collect();

        let binary = folder.read("app.exe");
        let mut expected = image().build();
        let mut succeeded = 0;
        for (run, output) in ended.iter().enumerate() {
            let error = String::from_utf8_lossy(&output.stderr);
            let offset = CODE_OFFSET + run;
            match output.status.code() {
                Some(0) => {
                    succeeded += 1;
                    assert_eq!(
                        binary[offset],
                        !built(run),
                        "trial {trial}: run {run} succeeded and its patch is gone"
                    );
                }
                // Windows refuses the opening, Unix the lock.
                Some(1) => assert!(
                    error.contains("for writing") || error.contains("holds a lock"),
                    "trial {trial}: {error}"
                ),
                code => panic!("trial {trial}: run {run} ended with {code:?}: {error}"),
            }
            if binary[offset] == !built(run) {
                expected[offset] = !built(run);
            }
        }
        assert!(succeeded > 0, "trial {trial}: no run succeeded");
        assert!(binary == expected, "trial {trial}: the binary is damaged");
    }
}

/// Pairs of a `format` onto its own patch file and a `create` over it.
const PAIRS: usize = 40;

#[test]
fn a_format_onto_its_own_file_never_erases_what_another_run_wrote() {
    let folder = Folder::new();
    folder.write("app.exe", image().build());
    folder.write(
        "new.exe",
        image().bytes_at(CODE_OFFSET + 4, &[!built(4)]).build(),
    );
    let old = format!(">app.exe\n{}", line(0, !built(0)));
    let created = format!("{:016X}:{:02X}->{:02X}", CODE + 4, built(4), !built(4));

    for pair in 0..PAIRS {
        folder.write("a.1337", &old);
        let runs = [
            vec![
                "format",
                "a.1337",
                "--address-width",
                "32",
                "--output",
                "a.1337",
            ],
            vec![
                "create",
                "app.exe",
                "new.exe",
                "--module",
                "app.exe",
                "--output",
                "a.1337",
                "--if-exists",
                "overwrite",
            ],
        ]
        .map(|arguments| {
            folder
                .process()
                .args(arguments)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("a started run")
        });
        let [_, create] = runs.map(|mut run| run.wait().expect("an ended run"));

        let content = String::from_utf8(folder.read("a.1337")).expect("text");
        // The later format of a pair rewrites what create wrote, in the narrow form.
        let narrow = &created[8..];
        assert!(
            !create.success() || content.contains(narrow),
            "pair {pair}: {content}"
        );
    }
}

//! Where the loader looks for a relative library reference: the rule
//! measured on ngspice 47 and written up in `docs/modelcard.md`. The
//! working directory is the first place looked, and it belongs to the
//! whole process, so this test is alone in its binary: it changes the
//! working directory while it runs.

use std::path::{Path, PathBuf};

use capsaicin_modelcard::Library;

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn the_working_directory_is_looked_in_first() {
    let dir = std::env::temp_dir().join(format!("capsaicin-modelcard-cwd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // The deck of the oracle measurement sat beside the entry file and was
    // run from a separate, empty directory. The loader has no deck: the
    // entry file is what it is given, by absolute path.
    let root = write(
        &dir,
        "lib/root.spice",
        ".lib tt\n.include \"devices/nmos.lib\"\n.endl tt\n",
    );
    write(&dir, "lib/devices/nmos.lib", ".include \"more.sp\"\n");
    std::fs::create_dir_all(dir.join("work")).unwrap();
    let all = ["work/more.sp", "lib/more.sp", "lib/devices/more.sp"];

    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(dir.join("work")).unwrap();
    let outcome = std::panic::catch_unwind(|| {
        let value = |copies: &[(&str, &str)]| {
            for at in all {
                let _ = std::fs::remove_file(dir.join(at));
            }
            for (at, text) in copies {
                write(&dir, at, text);
            }
            Library::load_section(&root, "tt").unwrap().global("v")
        };
        assert_eq!(
            value(&[("work/more.sp", ".param v=9\n")]),
            Some(9.0),
            "a copy in the working directory only is found"
        );
        assert_eq!(
            value(&[
                ("work/more.sp", ".param v=9\n"),
                ("lib/more.sp", ".param v=3\n"),
                ("lib/devices/more.sp", ".param v=5\n"),
            ]),
            Some(9.0),
            "a copy in the working directory wins over one beside the entry file and one beside the carrying file"
        );
        // A reference in the entry file itself is looked up the same way.
        write(
            &dir,
            "lib/flat.spice",
            ".lib tt\n.include \"more.sp\"\n.endl tt\n",
        );
        for at in all {
            let _ = std::fs::remove_file(dir.join(at));
        }
        write(&dir, "lib/more.sp", ".param v=3\n");
        assert_eq!(
            Library::load_section(dir.join("lib/flat.spice"), "tt")
                .unwrap()
                .global("v"),
            Some(3.0),
            "a card in the entry file finds the copy beside it"
        );
        write(&dir, "work/more.sp", ".param v=9\n");
        assert_eq!(
            Library::load_section(dir.join("lib/flat.spice"), "tt")
                .unwrap()
                .global("v"),
            Some(9.0),
            "and one in the working directory first"
        );
        let parent = write(&dir, "lib/parent.spice", ".include \"../more.sp\"\n");
        write(&dir, "more.sp", ".param v=7\n");
        assert_eq!(
            Library::load(parent).unwrap().global("v"),
            Some(7.0),
            "a leading parent component changes the working-directory candidate"
        );
    });
    std::env::set_current_dir(&home).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    outcome.unwrap();
}

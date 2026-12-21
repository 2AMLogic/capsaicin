//! Where the manifest and the corpus home are found: an explicit path, the
//! environment, then a default. `capsaicin-corpus` and `capsaicin-profile`
//! both resolve them here.

use std::{
    io,
    path::{Path, PathBuf},
};

/// Environment variable naming the manifest instead of the search upwards
/// from the current directory.
pub const MANIFEST_ENV: &str = "CAPSAICIN_CORPUS_MANIFEST";

/// Environment variable naming the corpus home when no path is given.
pub const HOME_ENV: &str = "CAPSAICIN_CORPUS_HOME";

/// The manifest: `given`, else the one `$CAPSAICIN_CORPUS_MANIFEST` names,
/// else `corpus/manifest.toml` in the current directory or its nearest
/// ancestor that has it. A given path must be a file: when it is not, nothing
/// else is consulted. `Ok(None)` when nothing names one; `Err` only when the
/// current directory cannot be read.
pub fn find_manifest(given: Option<&Path>) -> io::Result<Option<PathBuf>> {
    if let Some(path) = given {
        return Ok(path.is_file().then(|| path.to_path_buf()));
    }
    if let Some(path) = std::env::var_os(MANIFEST_ENV) {
        return Ok(Some(PathBuf::from(path)));
    }
    Ok(manifest_upwards(&std::env::current_dir()?))
}

/// `corpus/manifest.toml` in `start` or its nearest ancestor that has it.
fn manifest_upwards(start: &Path) -> Option<PathBuf> {
    let mut dir = start.to_path_buf();
    loop {
        let candidate = dir.join("corpus/manifest.toml");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// The corpus home: `given`, else the directory `$CAPSAICIN_CORPUS_HOME`
/// names, else `capsaicin/corpus` under `$XDG_CACHE_HOME`, else under
/// `$HOME/.cache`, else under the current directory.
pub fn corpus_home(given: Option<&Path>) -> PathBuf {
    if let Some(path) = given {
        return path.to_path_buf();
    }
    if let Some(path) = std::env::var_os(HOME_ENV) {
        return PathBuf::from(path);
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("capsaicin/corpus")
}

/// `path` made absolute: as it is when it already is, else joined to the
/// current directory. The oracle runs in a per-deck directory, where a
/// relative path would name another file.
pub fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        ffi::OsString,
        fs,
        sync::{Mutex, MutexGuard, PoisonError},
    };

    /// The resolvers read the environment of the process, so a test that
    /// sets one of its variables holds this until it ends. Every test that
    /// reads one of them takes the same lock.
    static ENV: Mutex<()> = Mutex::new(());

    /// Puts back the variables a test changed, also when an assertion fails.
    struct Restore(Vec<(&'static str, Option<OsString>)>);

    /// Sets each variable, to a value or to nothing, for as long as the
    /// returned guard lives.
    fn set(vars: &[(&'static str, Option<&str>)]) -> Restore {
        let before = vars
            .iter()
            .map(|(name, _)| (*name, std::env::var_os(name)))
            .collect();
        for (name, value) in vars {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
        Restore(before)
    }

    impl Drop for Restore {
        fn drop(&mut self) {
            for (name, value) in &self.0 {
                match value {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
    }

    fn hold_environment() -> MutexGuard<'static, ()> {
        ENV.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[test]
    fn the_manifest_comes_from_the_argument_then_the_environment_then_a_walk_upwards() {
        let _environment = hold_environment();
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let _restore = set(&[(MANIFEST_ENV, Some("/from/the/variable"))]);

        // The argument wins and must be a file. When it is not, nothing else
        // is consulted.
        let file = here.join("Cargo.toml");
        assert_eq!(find_manifest(Some(&file)).unwrap(), Some(file));
        assert_eq!(
            find_manifest(Some(&here.join("no-such-manifest.toml"))).unwrap(),
            None
        );

        // The variable is honoured without a look at the file system.
        assert_eq!(
            find_manifest(None).unwrap(),
            Some(PathBuf::from("/from/the/variable"))
        );

        // Without either, corpus/manifest.toml is looked for upwards from
        // the current directory.
        std::env::remove_var(MANIFEST_ENV);
        let found = find_manifest(None)
            .unwrap()
            .expect("the checkout has a corpus manifest");
        assert_eq!(
            fs::canonicalize(&found).unwrap(),
            fs::canonicalize(here.join("../corpus/manifest.toml")).unwrap()
        );

        // The temp directory may itself be inside a checkout. Its nearest
        // manifest, if any, is visible until the fixture supplies a closer one.
        let temp_dir = std::env::temp_dir();
        let inherited_manifest = temp_dir
            .ancestors()
            .map(|dir| dir.join("corpus/manifest.toml"))
            .find(|path| path.is_file());
        let scratch = temp_dir.join(format!("capsaicin-corpus-paths-{}", std::process::id()));
        let outer = scratch.join("outer");
        let inner = outer.join("inner/deeper");
        fs::create_dir_all(outer.join("corpus")).unwrap();
        fs::create_dir_all(inner.join("corpus")).unwrap();
        assert_eq!(manifest_upwards(&inner), inherited_manifest);
        fs::write(outer.join("corpus/manifest.toml"), "").unwrap();
        assert_eq!(
            manifest_upwards(&inner),
            Some(outer.join("corpus/manifest.toml"))
        );
        assert_eq!(
            manifest_upwards(&outer),
            Some(outer.join("corpus/manifest.toml"))
        );
        fs::write(inner.join("corpus/manifest.toml"), "").unwrap();
        assert_eq!(
            manifest_upwards(&inner),
            Some(inner.join("corpus/manifest.toml"))
        );
        fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn the_home_comes_from_the_argument_then_the_environment_then_the_cache_base() {
        let _environment = hold_environment();
        let _restore = set(&[
            (HOME_ENV, Some("/from/the/variable")),
            ("XDG_CACHE_HOME", Some("/from/xdg")),
            ("HOME", Some("/from/home")),
        ]);

        // The argument wins, then the variable.
        assert_eq!(
            corpus_home(Some(Path::new("/given"))),
            PathBuf::from("/given")
        );
        assert_eq!(corpus_home(None), PathBuf::from("/from/the/variable"));

        // Then capsaicin/corpus under the cache: $XDG_CACHE_HOME, else
        // $HOME/.cache, else the current directory.
        std::env::remove_var(HOME_ENV);
        assert_eq!(
            corpus_home(None),
            PathBuf::from("/from/xdg/capsaicin/corpus")
        );
        std::env::remove_var("XDG_CACHE_HOME");
        assert_eq!(
            corpus_home(None),
            PathBuf::from("/from/home/.cache/capsaicin/corpus")
        );
        std::env::remove_var("HOME");
        assert_eq!(corpus_home(None), PathBuf::from("./capsaicin/corpus"));
    }

    #[test]
    fn a_relative_path_is_joined_to_the_current_directory_and_an_absolute_one_kept() {
        let here = std::env::current_dir().unwrap();
        assert_eq!(
            absolute(Path::new("scratch/home")),
            here.join("scratch/home")
        );
        assert_eq!(
            absolute(Path::new("./capsaicin/corpus")),
            here.join("./capsaicin/corpus")
        );
        assert_eq!(
            absolute(Path::new("/already/absolute")),
            PathBuf::from("/already/absolute")
        );
    }
}

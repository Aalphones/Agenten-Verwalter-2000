use std::env;
use std::path::PathBuf;

const EXE: &str = if cfg!(windows) { "agy.exe" } else { "agy" };

pub fn find_agy() -> Option<PathBuf> {
    env::var_os("VERWALTER_GEMINI_PATH")
        .map(PathBuf::from)
        .filter(|file| file.is_file())
        .or_else(|| {
            env::split_paths(&env::var_os("PATH")?)
                .filter(|dir| dir.is_absolute())
                .map(|dir| dir.join(EXE))
                .find(|file| file.is_file())
        })
        .or_else(|| {
            env::var_os("LOCALAPPDATA")
                .map(|base| PathBuf::from(base).join("agy/bin").join(EXE))
                .filter(|file| file.is_file())
        })
}

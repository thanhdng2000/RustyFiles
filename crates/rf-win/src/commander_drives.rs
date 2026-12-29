//! Fork custom, Commander mode: whether a trusted Ferry device's own folder can take files now (`rf-app` `commander_ferry.rs`).

use std::path::Path;

/// Whether `dir` can take files without probing the disk: a drive letter is looked up in `drives` (`GetLogicalDrives`'s mask), a
/// network path counts as there (asking a sleeping NAS can take tens of seconds; making the folder decides). Pure.
pub fn reachable(dir: &Path, drives: u32) -> bool {
    let text = dir.to_string_lossy();
    if text.starts_with("\\\\") {
        return true;
    }
    let mut chars = text.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(letter), Some(':'), Some('\\' | '/')) if letter.is_ascii_alphabetic() => {
            let bit = letter.to_ascii_uppercase() as u32 - 'A' as u32;
            drives & (1 << bit) != 0
        }
        _ => false,
    }
}

/// [`reachable`] with this PC's drives now (no disk is touched).
pub fn reachable_now(dir: &Path) -> bool {
    reachable(dir, unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachable_reads_the_drive_list_and_never_probes_the_network() {
        let c_and_f = (1 << 2) | (1 << 5);
        assert!(reachable(Path::new("F:\\Phone"), c_and_f));
        assert!(!reachable(Path::new("Q:\\Phone"), c_and_f));
        assert!(reachable(Path::new("\\\\nas\\photos\\iPhone"), 0));
        assert!(!reachable(Path::new("relative\\dir"), c_and_f));
    }
}

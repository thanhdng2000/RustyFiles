//! Fork custom, Commander mode: what a file received from a Ferry device does when its name is already in the folder it goes
//! into, for a device whose "Replace a file that is the same" switch is on (`rf-app` `commander_ferry.rs`). The same name, type and
//! size: the new file takes the old one's place. The same name with another size or another type: the time it came goes before its
//! extension, "anh1_20270101_1329.jpg". A name that is free stays as it is.
//!
//! Asked twice: when Ferry names a file in the device's folder, and when the file organizer moves it on from there.
//!
//! Blocking: call from a worker thread.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rf_core::organize::numbered_name;
use rf_core::organize::safety::is_partial_download;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY, FIND_FIRST_EX_FLAGS, FindClose, FindExInfoBasic, FindExSearchNameMatch, FindFirstFileExW, FindNextFileW, MOVEFILE_REPLACE_EXISTING, MoveFileExW, WIN32_FIND_DATAW,
};
use windows::core::PCWSTR;

use crate::organize::{exists, move_no_replace};
use crate::wide::long_path;

/// Two files of one name and two types that came this close together are one arrival (a photo's HEIC and JPG), not a clash.
const TOGETHER: Duration = Duration::from_secs(60);

/// The most UTF-16 units a file name has.
const MAX_NAME: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// Nothing has the name.
    Free,
    /// The same name, type and size is there: the new file takes its place.
    Replace,
    /// The name to use instead (free a moment ago).
    Rename(String),
}

/// "_yyyymmdd_hhmm" of now.
pub fn stamp_now() -> String {
    stamp(chrono::Local::now().naive_local())
}

fn stamp(t: chrono::NaiveDateTime) -> String {
    t.format("_%Y%m%d_%H%M").to_string()
}

/// The name without its extension, and the extension ("" when it has none).
fn split(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i + 1..]),
        _ => (name, ""),
    }
}

/// `name` with `stamp` before its extension, the stem cut short when the whole would be too long.
fn stamped(name: &str, stamp: &str) -> String {
    let (stem, ext) = split(name);
    let end = if ext.is_empty() { stamp.to_string() } else { format!("{stamp}.{ext}") };
    let mut stem = stem.to_string();
    while stem.encode_utf16().count() + end.encode_utf16().count() > MAX_NAME && stem.pop().is_some() {}
    stem + &end
}

/// The stamped name, numbered when it is taken too.
fn free_stamped(folder: &Path, name: &str, stamp: &str) -> String {
    let base = stamped(name, stamp);
    if !exists(&folder.join(&base)) {
        return base;
    }
    (2..).map(|n| numbered_name(&base, n)).find(|n| !exists(&folder.join(n))).unwrap_or(base)
}

/// What a received file `name` of `size` bytes that came at `came` does in `folder`.
pub fn place(folder: &Path, name: &str, size: u64, came: SystemTime, stamp: &str) -> Place {
    match std::fs::symlink_metadata(folder.join(name)) {
        // (a read-only file is one somebody keeps: it is not written over)
        Ok(m) if m.is_file() && m.len() == size && !m.permissions().readonly() => Place::Replace,
        Ok(_) => Place::Rename(free_stamped(folder, name, stamp)),
        Err(_) if other_type(folder, name, came) => Place::Rename(free_stamped(folder, name, stamp)),
        Err(_) => Place::Free,
    }
}

/// Is there an earlier file of this name with another extension? Asks the file system for that one stem, not for the whole folder.
fn other_type(folder: &Path, name: &str, came: SystemTime) -> bool {
    let (stem, ext) = split(name);
    let pattern = long_path(&folder.join(format!("{stem}.*")));
    let mut data = WIN32_FIND_DATAW::default();
    let Ok(find) = (unsafe { FindFirstFileExW(PCWSTR(pattern.as_ptr()), FindExInfoBasic, (&raw mut data).cast(), FindExSearchNameMatch, None, FIND_FIRST_EX_FLAGS(0)) }) else {
        return false;
    };
    struct Find(HANDLE);
    impl Drop for Find {
        fn drop(&mut self) {
            let _ = unsafe { FindClose(self.0) };
        }
    }
    let find = Find(find);
    loop {
        let len = data.cFileName.iter().position(|&c| c == 0).unwrap_or(data.cFileName.len());
        let found = String::from_utf16_lossy(&data.cFileName[..len]);
        // ("anh1.*" also finds "anh1.tar.gz", and a folder)
        let (s, e) = split(&found);
        if data.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY.0 == 0
            && s.to_lowercase() == stem.to_lowercase()
            && e.to_lowercase() != ext.to_lowercase()
            && !is_partial_download(&found)
            && !together(created(&data), came)
        {
            return true;
        }
        if unsafe { FindNextFileW(find.0, &mut data) }.is_err() {
            return false;
        }
    }
}

fn together(a: SystemTime, b: SystemTime) -> bool {
    a.duration_since(b).or_else(|_| b.duration_since(a)).is_ok_and(|d| d < TOGETHER)
}

fn created(data: &WIN32_FIND_DATAW) -> SystemTime {
    // (100 ns steps since 1601)
    const TO_UNIX: u64 = 116_444_736_000_000_000;
    let t = (data.ftCreationTime.dwHighDateTime as u64) << 32 | data.ftCreationTime.dwLowDateTime as u64;
    SystemTime::UNIX_EPOCH + Duration::from_nanos(t.saturating_sub(TO_UNIX).saturating_mul(100))
}

/// Moves the received file `src` to `dest` by the rule above; returns where it ended up. The old file leaves only as the new one
/// takes its name; one that cannot be replaced (open in another program) stays, and the new file gets the stamped name.
pub fn move_received(src: &Path, dest: &Path, stamp: &str) -> std::io::Result<PathBuf> {
    let meta = std::fs::symlink_metadata(src)?;
    let came = meta.created().unwrap_or_else(|_| SystemTime::now());
    let folder = dest.parent().unwrap_or(Path::new(""));
    let name = dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for _ in 0..60 {
        let to = match place(folder, &name, meta.len(), came, stamp) {
            Place::Free => dest.to_path_buf(),
            Place::Rename(n) => folder.join(n),
            Place::Replace => match replace(src, dest) {
                Ok(()) => return Ok(dest.to_path_buf()),
                Err(e) if !exists(src) => return Err(e),
                Err(e) => {
                    log::info!("received: {} could not be replaced: {e}", dest.display());
                    folder.join(free_stamped(folder, &name, stamp))
                }
            },
        };
        match move_no_replace(src, &to) {
            Ok(()) => return Ok(to),
            // (taken between the look and the move)
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

/// `src` takes the place of the file `dest`, in one step: there is no moment without a file of that name.
fn replace(src: &Path, dest: &Path) -> std::io::Result<()> {
    match rename_over(src, dest) {
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {}
        r => return r,
    }
    // another drive: the copy is whole, under a name of its own, before the old file goes
    let tmp = crate::organize::copy_to_folder(src, dest.parent().unwrap_or(Path::new("")))?;
    if let Err(e) = rename_over(&tmp, dest) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let _ = crate::fastcopy::keep_created_date(src, dest);
    // (a source that stays is a second copy of a file that is safe: said, not undone)
    if let Err(e) = std::fs::remove_file(src) {
        log::warn!("received: {} is copied, but could not be removed: {e}", src.display());
    }
    Ok(())
}

fn rename_over(from: &Path, to: &Path) -> std::io::Result<()> {
    let (a, b) = (long_path(from), long_path(to));
    unsafe { MoveFileExW(PCWSTR(a.as_ptr()), PCWSTR(b.as_ptr()), MOVEFILE_REPLACE_EXISTING) }.map_err(|e| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: &str = "_20270101_1329";

    /// A folder of its own under the temp folder, removed at the end.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let p = std::env::temp_dir().join(format!("rf-received-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(p.join("Photo")).unwrap();
            Dir(p)
        }
        fn write(&self, rel: &str, body: &str) -> PathBuf {
            let p = self.0.join(rel);
            std::fs::write(&p, body).unwrap();
            p
        }
        fn read(&self, rel: &str) -> String {
            std::fs::read_to_string(self.0.join(rel)).unwrap()
        }
        fn photos(&self) -> Vec<String> {
            let mut v: Vec<String> = std::fs::read_dir(self.0.join("Photo")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            v.sort();
            v
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn later() -> SystemTime {
        SystemTime::now() + Duration::from_secs(600)
    }

    #[test]
    fn the_stamp_is_the_date_and_the_minute_before_the_extension() {
        let t = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap().and_hms_opt(13, 29, 5).unwrap();
        assert_eq!(stamped("anh1.jpg", &stamp(t)), "anh1_20270101_1329.jpg");
        assert_eq!(stamped("LICENSE", S), "LICENSE_20270101_1329");
        assert_eq!(stamped(".gitignore", S), ".gitignore_20270101_1329");
        let long = stamped(&format!("{}.jpg", "ả".repeat(251)), S);
        assert_eq!(long.encode_utf16().count(), 255);
        assert!(long.ends_with("_20270101_1329.jpg"));
    }

    #[test]
    fn the_same_name_type_and_size_is_replaced() {
        let d = Dir::new("same");
        d.write(r"Photo\anh1.jpg", "old!");
        let src = d.write("ANH1.JPG", "new!");
        let to = move_received(&src, &d.0.join(r"Photo\ANH1.JPG"), S).unwrap();
        assert_eq!(to, d.0.join(r"Photo\ANH1.JPG"));
        assert_eq!(d.photos().len(), 1);
        assert_eq!(d.read(r"Photo\anh1.jpg"), "new!");
        assert!(!src.exists());
    }

    #[test]
    fn another_size_gets_the_stamp_and_then_a_number() {
        let d = Dir::new("size");
        d.write(r"Photo\anh1.jpg", "old");
        let dest = d.0.join(r"Photo\anh1.jpg");
        move_received(&d.write("anh1.jpg", "longer"), &dest, S).unwrap();
        move_received(&d.write("anh1.jpg", "longest"), &dest, S).unwrap();
        assert_eq!(d.photos(), ["anh1.jpg", "anh1_20270101_1329 (2).jpg", "anh1_20270101_1329.jpg"]);
        assert_eq!(d.read(r"Photo\anh1.jpg"), "old");
        assert_eq!(d.read(r"Photo\anh1_20270101_1329.jpg"), "longer");
    }

    #[test]
    fn another_type_gets_the_stamp_unless_both_came_together() {
        let d = Dir::new("type");
        let photos = d.0.join("Photo");
        d.write(r"Photo\anh1.heic", "abc");
        assert_eq!(place(&photos, "anh1.jpg", 3, later(), S), Place::Rename("anh1_20270101_1329.jpg".into()));
        assert_eq!(place(&photos, "anh1.jpg", 3, SystemTime::now(), S), Place::Free, "one photo in two types");
        // not the same name: a longer one, a folder, a transfer that is not over
        assert_eq!(place(&photos, "anh.jpg", 3, later(), S), Place::Free);
        d.write(r"Photo\b.tar.gz", "abc");
        assert_eq!(place(&photos, "b.jpg", 3, later(), S), Place::Free);
        std::fs::create_dir(photos.join("c.d")).unwrap();
        assert_eq!(place(&photos, "c.jpg", 3, later(), S), Place::Free);
        d.write(r"Photo\e.jpg.ferrying", "abc");
        assert_eq!(place(&photos, "e.jpg", 3, later(), S), Place::Free);
    }

    #[test]
    fn a_new_name_stays_as_it_is() {
        let d = Dir::new("new");
        move_received(&d.write("anh2.jpg", "x"), &d.0.join(r"Photo\anh2.jpg"), S).unwrap();
        assert_eq!(d.photos(), ["anh2.jpg"]);
    }

    #[test]
    fn a_folder_or_a_read_only_file_is_never_replaced() {
        let d = Dir::new("kept");
        let photos = d.0.join("Photo");
        std::fs::create_dir(photos.join("a.jpg")).unwrap();
        assert_eq!(place(&photos, "a.jpg", 0, later(), S), Place::Rename("a_20270101_1329.jpg".into()));
        let kept = d.write(r"Photo\b.jpg", "abc");
        let mut perm = std::fs::metadata(&kept).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&kept, perm.clone()).unwrap();
        assert_eq!(place(&photos, "b.jpg", 3, later(), S), Place::Rename("b_20270101_1329.jpg".into()));
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&kept, perm).unwrap();
    }

    #[test]
    fn a_file_another_program_holds_stays_and_the_new_one_gets_the_stamp() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = Dir::new("held");
        let old = d.write(r"Photo\anh1.jpg", "old!");
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&old).unwrap();
        move_received(&d.write("anh1.jpg", "new!"), &old, S).unwrap();
        drop(held);
        assert_eq!(d.read(r"Photo\anh1.jpg"), "old!");
        assert_eq!(d.read(r"Photo\anh1_20270101_1329.jpg"), "new!");
    }
}

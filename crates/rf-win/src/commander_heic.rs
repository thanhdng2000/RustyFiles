//! Fork custom, Commander mode: a trusted Ferry device's HEIC photos turned into JPG once they arrived (`rf-app`
//! `commander_ferry.rs`). Every function blocks: run it off the interface thread.

use std::io::BufReader;
use std::path::{Path, PathBuf};

use rf_convert::{Metadata, Picture, PictureFormat, PictureOptions};

/// Whether `path` names a HEIC / HEIF photo, by its extension in any case.
fn is_heic(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("heic") || e.eq_ignore_ascii_case("heif"))
}

/// Every HEIC / HEIF file among `paths` and inside the folders among them (an iPhone album arrives as a folder). Links are not
/// followed, so a link to a big folder elsewhere is not walked.
pub fn heic_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo: Vec<PathBuf> = paths.to_vec();
    while let Some(p) = todo.pop() {
        let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
        if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&p) {
                todo.extend(entries.flatten().map(|e| e.path()));
            }
        } else if meta.is_file() && is_heic(&p) {
            out.push(p);
        }
    }
    out
}

/// `source` as a JPG beside it (quality 95, its EXIF kept, the picture upright). A name that is taken gets " (2)": nothing is
/// written over. Gives the new file.
pub fn to_jpg(source: &Path) -> anyhow::Result<PathBuf> {
    crate::shell::ensure_com();
    let dir = source.parent().ok_or_else(|| anyhow::anyhow!("{} has no folder", source.display()))?;
    let decoded = crate::look::decode::decode_whole(source)?;
    let (frame, _) = decoded.frames.into_iter().next().ok_or_else(|| anyhow::anyhow!("the picture has no frame"))?;
    // (the decoder gives BGRA, already turned upright)
    let mut rgba = frame.data;
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    // the image crate cannot read a HEIF container's EXIF; kamadak-exif can (and reads a JPEG's too). `prepare_exif` sets its
    // orientation to 1, since the pixels are already turned.
    let exif = std::fs::File::open(source)
        .ok()
        .and_then(|f| exif::Reader::new().read_from_container(&mut BufReader::new(f)).ok())
        .and_then(|e| rf_convert::prepare_exif(e.buf(), Metadata::Keep));
    let options = PictureOptions { quality: 95, metadata: Metadata::Keep, ..Default::default() };
    let bytes = rf_convert::encode_picture_with(Picture { width: frame.width, height: frame.height, rgba: &rgba }, PictureFormat::Jpeg, &options, exif.as_deref())?;
    Ok(rf_convert::write_new(dir, &rf_convert::target_name(source, "jpg"), &bytes)?)
}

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

/// Moves `source` into a `HEIC` folder beside it (made when missing), under " (2)" and so on when its name is taken there.
pub fn put_aside(source: &Path) -> anyhow::Result<PathBuf> {
    let dir = source.parent().ok_or_else(|| anyhow::anyhow!("{} has no folder", source.display()))?.join("HEIC");
    std::fs::create_dir_all(&dir)?;
    let stem = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = source.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    for n in 1u32.. {
        let name = if n == 1 { format!("{stem}{ext}") } else { format!("{stem} ({n}){ext}") };
        let to = dir.join(name);
        if std::fs::symlink_metadata(&to).is_err() {
            // another program may hold the new file for a moment (the indexer, an antivirus, the Mark of the Web being written):
            // asked again for about two seconds before giving up
            let mut tries = 0;
            loop {
                match std::fs::rename(source, &to) {
                    Ok(()) => return Ok(to),
                    Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(32) => {
                        tries += 1;
                        if tries == 20 {
                            return Err(e.into());
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }
    unreachable!("the loop over names only ends by returning")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rf-commander-heic-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn heic_files_finds_them_in_folders_any_case() {
        let dir = temp("find");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for f in ["a.HEIC", "sub/b.heif", "c.jpg", "sub/d.png"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let mut found = heic_files(&[dir.join("a.HEIC"), dir.join("sub"), dir.join("c.jpg")]);
        found.sort();
        assert_eq!(found, vec![dir.join("a.HEIC"), dir.join("sub").join("b.heif")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn put_aside_makes_the_heic_folder_and_never_overwrites() {
        let dir = temp("aside");
        std::fs::write(dir.join("x.heic"), b"one").unwrap();
        assert_eq!(put_aside(&dir.join("x.heic")).unwrap(), dir.join("HEIC").join("x.heic"));
        std::fs::write(dir.join("x.heic"), b"two").unwrap();
        assert_eq!(put_aside(&dir.join("x.heic")).unwrap(), dir.join("HEIC").join("x (2).heic"));
        assert_eq!(std::fs::read(dir.join("HEIC").join("x.heic")).unwrap(), b"one");
        assert!(!dir.join("x.heic").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file another program holds for a moment (the indexer, an antivirus, the Mark of the Web being written) still moves.
    #[test]
    fn put_aside_waits_for_a_file_held_for_a_moment() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp("held");
        let file = dir.join("held.heic");
        std::fs::write(&file, b"x").unwrap();
        let hold = std::fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            drop(hold);
        });
        assert_eq!(put_aside(&file).unwrap(), dir.join("HEIC").join("held.heic"));
        t.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A drive letter is asked of the drive list (no disk is touched); a network path is never probed.
    #[test]
    fn reachable_reads_the_drive_list_and_never_probes_the_network() {
        let c_and_f = (1 << 2) | (1 << 5);
        assert!(reachable(Path::new("F:\\Phone"), c_and_f));
        assert!(!reachable(Path::new("Q:\\Phone"), c_and_f));
        assert!(reachable(Path::new("\\\\nas\\photos\\iPhone"), 0));
        assert!(!reachable(Path::new("relative\\dir"), c_and_f));
    }

    /// The JPG lands beside its source under a free name, upright, with orientation 1 in its EXIF.
    #[test]
    fn to_jpg_keeps_a_taken_name_and_turns_upright() {
        let dir = temp("jpg");
        let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/look/rot6.jpg");
        let source = dir.join("rot6.heic");
        std::fs::copy(&sample, &source).unwrap();
        std::fs::copy(&sample, dir.join("rot6.jpg")).unwrap();
        let made = to_jpg(&source).unwrap();
        assert_eq!(made, dir.join("rot6 (2).jpg"));
        let stored = image::open(&sample).unwrap();
        let out = image::open(&made).unwrap();
        assert_eq!((out.width(), out.height()), (stored.height(), stored.width()));
        let exif = exif::Reader::new().read_from_container(&mut BufReader::new(std::fs::File::open(&made).unwrap())).unwrap();
        let orientation = exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0));
        assert_eq!(orientation, Some(1), "the pixels are turned, so the note must not turn them again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A real iPhone photo (`RF_HEIC_SAMPLE`) through Windows' HEIF codec.
    #[test]
    #[ignore = "needs the HEIF codec and a sample in RF_HEIC_SAMPLE"]
    fn a_real_heic_becomes_a_jpg() {
        let dir = temp("real");
        let source = dir.join("photo.heic");
        std::fs::copy(std::env::var("RF_HEIC_SAMPLE").unwrap(), &source).unwrap();
        let made = to_jpg(&source).unwrap();
        assert!(image::open(&made).unwrap().width() > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

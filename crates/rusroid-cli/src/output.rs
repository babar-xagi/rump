use std::{
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::Path,
};

// Stage beside the destination so rename is atomic on Linux, including WSL2.
// Read the staged file back and compare with the compiler's complete output.
pub fn replace(destination: &Path, apk: &[u8]) -> io::Result<()> {
    stage(destination, |file| {
        file.write_all(apk)?;
        file.sync_all()?;
        check(file, apk)
    })
}

fn stage(
    destination: &Path,
    write_and_check: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = destination.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    for attempt in 0..100 {
        let tmp = parent.join(format!(".rusroid-{}-{attempt}.tmp", std::process::id()));
        let mut file = match File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&tmp)
        {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            other => other?,
        };
        let result = write_and_check(&mut file).and_then(|_| fs::rename(&tmp, destination));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        return result;
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn check(file: &mut File, expected: &[u8]) -> io::Result<()> {
    file.rewind()?;
    let mut actual = vec![0; expected.len()];
    file.read_exact(&mut actual)?;
    if actual != expected || file.metadata()?.len() != expected.len() as u64 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrupt_staged_bytes_preserve_previous_apk() {
        let dir = std::env::temp_dir().join(format!("rusroid-stage-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let dest = dir.join("app.apk");
        let valid = rusroid::App::new(rusroid::Screen::new("dev.example.test", "Test").counter(0))
            .validate()
            .unwrap()
            .unsigned_apk();
        replace(&dest, &valid).unwrap();
        let result = stage(&dest, |file| {
            let mut damaged = valid.clone();
            damaged[0] ^= 1;
            file.write_all(&damaged)?;
            check(file, &valid)
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(&dest).unwrap(), valid);
        fs::remove_file(dest).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

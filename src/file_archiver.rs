use std::{
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
};
use zip::{ZipWriter, result::ZipError, write::SimpleFileOptions};

#[derive(Debug)]
pub struct ZipArchiver {
    src_dir: PathBuf,
    dest_zip_fname: PathBuf,
    compress_method: zip::CompressionMethod,
}

impl ZipArchiver {
    #[must_use]
    pub fn new(src_dir: impl AsRef<Path>, dest_zip_fname: impl AsRef<Path>) -> Self {
        Self {
            src_dir: src_dir.as_ref().to_path_buf(),
            dest_zip_fname: dest_zip_fname.as_ref().to_path_buf(),
            compress_method: zip::CompressionMethod::Deflated,
        }
    }

    fn collect_entries(dir: &Path, entries: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            entries.push(path.clone());
            if path.is_dir() {
                Self::collect_entries(&path, entries)?;
            }
        }
        Ok(())
    }

    fn open_writer<T: Write + Seek + Read>(
        &self,
        writer: T,
        append: bool,
    ) -> zip::result::ZipResult<ZipWriter<T>> {
        if append {
            ZipWriter::new_append(writer)
        } else {
            Ok(ZipWriter::new(writer))
        }
    }

    fn zip_dir<T: Write + Seek + Read>(
        &self,
        dir_entries: &[PathBuf],
        zip: &mut ZipWriter<T>,
    ) -> zip::result::ZipResult<()> {
        let options = SimpleFileOptions::default()
            .compression_method(self.compress_method)
            .unix_permissions(0o755);

        for entry_path in dir_entries {
            let rel_path = entry_path
                .strip_prefix(&self.src_dir)
                .map_err(|_| ZipError::FileNotFound)?;
            let entry_name = rel_path
                .to_str()
                .ok_or(ZipError::UnsupportedArchive("Non-UTF-8 path"))?
                .replace('\\', "/");

            if entry_path.is_file() {
                log::info!("[+] Adding file {:?} as {:?}...", entry_path, entry_name);
                zip.start_file(&entry_name, options)?;
                let mut fh = File::open(entry_path)?;
                io::copy(&mut fh, zip)?;
            } else if !entry_name.is_empty() {
                log::info!("[+] Adding dir {:?} as {:?}...", entry_path, entry_name);
                zip.add_directory(&entry_name, options)?;
            }
        }

        Ok(())
    }

    pub fn run(&self) -> zip::result::ZipResult<()> {
        if !self.src_dir.exists() {
            return Err(ZipError::FileNotFound);
        }

        let dst_exists = self.dest_zip_fname.exists();

        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.dest_zip_fname)?;

        let mut zip = self.open_writer(file, dst_exists)?;

        if self.src_dir.is_file() {
            let file_name = self
                .src_dir
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or(ZipError::FileNotFound)?;
            let options = SimpleFileOptions::default()
                .compression_method(self.compress_method)
                .unix_permissions(0o755);
            log::info!("[+] Adding file {:?} as {:?}...", self.src_dir, file_name);
            zip.start_file(file_name, options)?;
            let mut fh = File::open(&self.src_dir)?;
            io::copy(&mut fh, &mut zip)?;
        } else {
            let mut entries = Vec::new();
            Self::collect_entries(&self.src_dir, &mut entries)?;
            self.zip_dir(&entries, &mut zip)?;
        }

        zip.finish()?;
        log::info!("[+] Zip archived as {:?}.", self.dest_zip_fname);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use zip::ZipArchive;

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("yanked_test_{prefix}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn zips_single_file_and_reads_contents_back() {
        let base = unique_temp_dir("single_file");
        let src_file = base.join("hello.txt");
        let zip_path = base.join("hello.txt.zip");
        fs::write(&src_file, b"hello rust").unwrap();

        ZipArchiver::new(&src_file, &zip_path).run().unwrap();

        let mut archive = ZipArchive::new(File::open(&zip_path).unwrap()).unwrap();
        assert_eq!(archive.len(), 1);
        let mut entry = archive.by_name("hello.txt").unwrap();
        let mut content = String::new();
        entry.read_to_string(&mut content).unwrap();
        assert_eq!(content, "hello rust");

        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn zips_nested_directory_structure() {
        let base = unique_temp_dir("nested_dir");
        let src_dir = base.join("sample");
        let nested = src_dir.join("sub");
        let zip_path = base.join("sample.zip");
        fs::create_dir_all(&nested).unwrap();
        fs::write(src_dir.join("root.txt"), b"root").unwrap();
        fs::write(nested.join("leaf.txt"), b"leaf").unwrap();

        ZipArchiver::new(&src_dir, &zip_path).run().unwrap();

        let archive = ZipArchive::new(File::open(&zip_path).unwrap()).unwrap();
        let mut names: Vec<String> = archive
            .file_names()
            .map(|res| res.unwrap().into_owned())
            .collect();
        names.sort();
        assert!(names.contains(&"root.txt".to_string()));
        assert!(names.contains(&"sub/leaf.txt".to_string()));

        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn returns_not_found_for_missing_source() {
        let base = unique_temp_dir("missing");
        let missing = base.join("does_not_exist");
        let zip_path = base.join("out.zip");

        let err = ZipArchiver::new(&missing, &zip_path).run().unwrap_err();
        assert!(matches!(err, ZipError::FileNotFound));

        let _ = fs::remove_dir_all(base);
    }
}

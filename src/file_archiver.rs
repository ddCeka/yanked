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
                .ok_or(ZipError::UnsupportedArchive("Non-UTF-8 path"))?;

            if entry_path.is_file() {
                log::info!("[+] Adding file {:?} as {:?}...", entry_path, entry_name);
                zip.start_file(entry_name, options)?;
                let mut fh = File::open(entry_path)?;
                io::copy(&mut fh, zip)?;
            } else if !entry_name.is_empty() {
                log::info!("[+] Adding dir {:?} as {:?}...", entry_path, entry_name);
                zip.add_directory(entry_name, options)?;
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

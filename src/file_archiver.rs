use std::{
    cell::Cell,
    fs::{self, File},
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
};
use zip::{result::ZipError, write::SimpleFileOptions};

#[derive(Debug)]
pub struct ZipArchiver {
    m_src_dir: String,
    m_dest_zip_fname: String,
    m_dst_zip_exists: Cell<bool>,
    m_compress_method: zip::CompressionMethod,
}

impl ZipArchiver {
    #[must_use]
    pub fn new(src_dir: &str, dest_zip_fname: &str) -> Self {
        Self {
            m_src_dir: src_dir.to_string(),
            m_dest_zip_fname: dest_zip_fname.to_string(),
            m_dst_zip_exists: Cell::new(false),
            m_compress_method: zip::CompressionMethod::Deflated,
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

    fn zip_dir<T>(
        &self,
        dir_entries: &[PathBuf],
        prefix: &str,
        writer: T,
    ) -> zip::result::ZipResult<()>
    where
        T: Write + Seek + Read,
    {
        let mut zip = if self.m_dst_zip_exists.get() {
            zip::ZipWriter::new_append(writer)?
        } else {
            zip::ZipWriter::new(writer)
        };

        let options = SimpleFileOptions::default()
            .compression_method(self.m_compress_method)
            .unix_permissions(0o755);

        let mut file_buf = Vec::new();
        for entry_path in dir_entries {
            let entry_name = entry_path
                .strip_prefix(Path::new(prefix))
                .unwrap()
                .to_str()
                .unwrap();

            if entry_path.is_file() {
                log::info!("[+] Adding file {:?} as {:?}...", entry_path, entry_name);
                zip.start_file(entry_name, options)?;
                let mut fh = File::open(entry_path)?;

                fh.read_to_end(&mut file_buf)?;
                zip.write_all(&file_buf)?;
                file_buf.clear();
            } else if !entry_name.is_empty() {
                log::info!("[+] Adding dir {:?} as {:?}...", entry_path, entry_name);
                zip.add_directory(entry_name, options)?;
            }
        }

        zip.finish()?;
        Ok(())
    }

    pub fn run(&self) -> zip::result::ZipResult<()> {
        let src_path = Path::new(&self.m_src_dir);
        if !src_path.exists() {
            return Err(ZipError::FileNotFound);
        }

        let path = Path::new(&self.m_dest_zip_fname);
        if path.exists() {
            self.m_dst_zip_exists.set(true);
        }

        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;

        if src_path.is_file() {
            let parent = src_path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .and_then(|p| p.to_str())
                .unwrap_or(".");
            let target = if parent == "." {
                Path::new(".").join(src_path)
            } else {
                src_path.to_path_buf()
            };
            self.zip_dir(&[target], parent, file)?;
        } else {
            let mut entries = Vec::new();
            Self::collect_entries(src_path, &mut entries)?;
            self.zip_dir(&entries, &self.m_src_dir, file)?;
        }

        log::info!("[+] Zip archived as {:?}.", self.m_dest_zip_fname);

        Ok(())
    }
}

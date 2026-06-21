use crate::error::{Result, io_error};
use std::fs;
use std::path::{Path, PathBuf};

/// Trait for file system operations to enable testing and cross-platform support.
pub trait FileSystem: Send + Sync {
    fn read_to_string(&self, path: &Path) -> Result<String>;
    fn write(&self, path: &Path, contents: &str) -> Result<()>;
    fn exists(&self, path: &Path) -> bool;
    fn create_dir_all(&self, path: &Path) -> Result<()>;
    fn remove_file(&self, path: &Path) -> Result<()>;
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>>;
    fn symlink_metadata(&self, path: &Path) -> Result<fs::Metadata>;
    fn try_symlink(&self, source: &Path, destination: &Path) -> Result<()>;
}

/// Standard file system implementation using std::fs.
pub struct RealFileSystem;

impl FileSystem for RealFileSystem {
    fn read_to_string(&self, path: &Path) -> Result<String> {
        fs::read_to_string(path).map_err(|e| io_error(path.to_path_buf(), e))
    }

    fn write(&self, path: &Path, contents: &str) -> Result<()> {
        fs::write(path, contents).map_err(|e| io_error(path.to_path_buf(), e))
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn create_dir_all(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path).map_err(|e| io_error(path.to_path_buf(), e))
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        fs::remove_file(path).map_err(|e| io_error(path.to_path_buf(), e))
    }

    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let entries = fs::read_dir(path).map_err(|e| io_error(path.to_path_buf(), e))?;
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| io_error(path.to_path_buf(), e))?;
            paths.push(entry.path());
        }
        Ok(paths)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<fs::Metadata> {
        fs::symlink_metadata(path).map_err(|e| io_error(path.to_path_buf(), e))
    }

    fn try_symlink(&self, source: &Path, destination: &Path) -> Result<()> {
        #[cfg(unix)]
        {
            if destination.exists() {
                fs::remove_file(destination).map_err(|e| io_error(destination.to_path_buf(), e))?;
            }
            std::os::unix::fs::symlink(source, destination)
                .map_err(|e| io_error(destination.to_path_buf(), e))
        }
        #[cfg(windows)]
        {
            if destination.exists() {
                fs::remove_file(destination).map_err(|e| io_error(destination.to_path_buf(), e))?;
            }
            if source.is_dir() {
                std::os::windows::fs::symlink_dir(source, destination)
                    .map_err(|e| io_error(destination.to_path_buf(), e))
            } else {
                std::os::windows::fs::symlink_file(source, destination)
                    .map_err(|e| io_error(destination.to_path_buf(), e))
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            Err(crate::error::SyncError::InvalidConfig(
                "symlink is not supported on this platform".to_string(),
            ))
        }
    }
}

#[cfg(test)]
pub mod mock {
    use super::*;
    use std::collections::{BTreeMap, HashSet};
    use std::sync::Mutex;

    pub struct MockFileSystem {
        pub files: Mutex<BTreeMap<PathBuf, String>>,
        pub dirs: Mutex<HashSet<PathBuf>>,
        pub symlinks: Mutex<BTreeMap<PathBuf, PathBuf>>,
    }

    impl MockFileSystem {
        pub fn new() -> Self {
            Self::default()
        }
    }

    impl Default for MockFileSystem {
        fn default() -> Self {
            Self {
                files: Mutex::new(BTreeMap::new()),
                dirs: Mutex::new(HashSet::new()),
                symlinks: Mutex::new(BTreeMap::new()),
            }
        }
    }

    impl FileSystem for MockFileSystem {
        fn read_to_string(&self, path: &Path) -> Result<String> {
            self.files
                .lock()
                .unwrap()
                .get(path)
                .cloned()
                .ok_or_else(|| {
                    io_error(
                        path.to_path_buf(),
                        std::io::Error::from(std::io::ErrorKind::NotFound),
                    )
                })
        }

        fn write(&self, path: &Path, contents: &str) -> Result<()> {
            self.files
                .lock()
                .unwrap()
                .insert(path.to_path_buf(), contents.to_string());
            Ok(())
        }

        fn exists(&self, path: &Path) -> bool {
            self.files.lock().unwrap().contains_key(path)
                || self.dirs.lock().unwrap().contains(path)
                || self.symlinks.lock().unwrap().contains_key(path)
        }

        fn create_dir_all(&self, path: &Path) -> Result<()> {
            let mut dirs = self.dirs.lock().unwrap();
            let mut curr = PathBuf::new();
            for component in path.components() {
                curr.push(component);
                dirs.insert(curr.clone());
            }
            Ok(())
        }

        fn remove_file(&self, path: &Path) -> Result<()> {
            self.files.lock().unwrap().remove(path);
            self.symlinks.lock().unwrap().remove(path);
            Ok(())
        }

        fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
            let mut results = Vec::new();
            let files = self.files.lock().unwrap();
            for file_path in files.keys() {
                if file_path.parent() == Some(path) {
                    results.push(file_path.clone());
                }
            }
            let dirs = self.dirs.lock().unwrap();
            for dir_path in dirs.iter() {
                if dir_path.parent() == Some(path) {
                    results.push(dir_path.clone());
                }
            }
            Ok(results)
        }

        fn symlink_metadata(&self, _path: &Path) -> Result<fs::Metadata> {
            // Mocking metadata is complex, but we can skip it for simple doctor tests
            Err(crate::error::SyncError::InvalidConfig(
                "not implemented in mock".to_string(),
            ))
        }

        fn try_symlink(&self, source: &Path, destination: &Path) -> Result<()> {
            self.symlinks
                .lock()
                .unwrap()
                .insert(destination.to_path_buf(), source.to_path_buf());
            Ok(())
        }
    }
}

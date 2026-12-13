//! wasm32 stand-ins for the cap-std file handles used by the export writer.
//!
//! The browser has no descriptor-bound native file access yet. These types
//! keep cap-std's signatures so the native export code compiles unchanged,
//! backed by `std::fs`, which reports `Unsupported` at run time on
//! `wasm32-unknown-unknown`.

pub mod cap_std {
    #[derive(Clone, Copy)]
    pub struct AmbientAuthority;

    pub fn ambient_authority() -> AmbientAuthority {
        AmbientAuthority
    }

    pub mod fs {
        use std::fs;
        use std::io;
        use std::path::{Path, PathBuf};
        use std::time::SystemTime;

        #[derive(Clone, Debug, Default)]
        pub struct Dir {
            path: PathBuf,
        }

        impl Dir {
            pub fn open_ambient_dir(path: &Path, _: super::AmbientAuthority) -> io::Result<Self> {
                Ok(Self {
                    path: path.to_path_buf(),
                })
            }

            pub fn from_std_file(_file: fs::File) -> Self {
                Self::default()
            }

            pub fn path(&self) -> &Path {
                &self.path
            }

            pub fn open(&self, name: impl AsRef<Path>) -> io::Result<File> {
                fs::File::open(self.path.join(name)).map(File)
            }

            pub fn open_with(
                &self,
                name: impl AsRef<Path>,
                options: &OpenOptions,
            ) -> io::Result<File> {
                options.0.open(self.path.join(name)).map(File)
            }

            pub fn create_dir(&self, name: impl AsRef<Path>) -> io::Result<()> {
                fs::create_dir(self.path.join(name))
            }

            pub fn create_dir_with(
                &self,
                name: impl AsRef<Path>,
                _: &DirBuilder,
            ) -> io::Result<()> {
                fs::create_dir(self.path.join(name))
            }

            pub fn symlink_metadata(&self, name: impl AsRef<Path>) -> io::Result<Metadata> {
                fs::symlink_metadata(self.path.join(name)).map(Metadata)
            }

            pub fn metadata(&self, name: impl AsRef<Path>) -> io::Result<Metadata> {
                fs::metadata(self.path.join(name)).map(Metadata)
            }

            pub fn rename(
                &self,
                from: impl AsRef<Path>,
                to: &Dir,
                to_name: impl AsRef<Path>,
            ) -> io::Result<()> {
                fs::rename(self.path.join(from), to.path.join(to_name))
            }

            pub fn remove_file(&self, name: impl AsRef<Path>) -> io::Result<()> {
                fs::remove_file(self.path.join(name))
            }

            pub fn remove_open_dir(self) -> io::Result<()> {
                fs::remove_dir(self.path)
            }
        }

        #[derive(Debug)]
        pub struct File(pub fs::File);

        impl File {
            pub fn from_std(file: fs::File) -> Self {
                Self(file)
            }

            pub fn into_std(self) -> fs::File {
                self.0
            }

            pub fn try_clone(&self) -> io::Result<Self> {
                self.0.try_clone().map(Self)
            }

            pub fn metadata(&self) -> io::Result<Metadata> {
                self.0.metadata().map(Metadata)
            }

            pub fn sync_all(&self) -> io::Result<()> {
                self.0.sync_all()
            }
        }

        impl io::Read for File {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                self.0.read(out)
            }
        }

        impl io::Write for File {
            fn write(&mut self, data: &[u8]) -> io::Result<usize> {
                self.0.write(data)
            }

            fn flush(&mut self) -> io::Result<()> {
                self.0.flush()
            }
        }

        impl io::Seek for File {
            fn seek(&mut self, position: io::SeekFrom) -> io::Result<u64> {
                self.0.seek(position)
            }
        }

        #[derive(Debug)]
        pub struct Metadata(pub fs::Metadata);

        impl Metadata {
            pub fn is_dir(&self) -> bool {
                self.0.is_dir()
            }

            pub fn is_file(&self) -> bool {
                self.0.is_file()
            }

            pub fn len(&self) -> u64 {
                self.0.len()
            }

            pub fn modified(&self) -> io::Result<SystemTime> {
                self.0.modified()
            }
        }

        #[derive(Debug)]
        pub struct DirBuilder(fs::DirBuilder);

        impl Default for DirBuilder {
            fn default() -> Self {
                Self::new()
            }
        }

        impl DirBuilder {
            pub fn new() -> Self {
                Self(fs::DirBuilder::new())
            }

            pub fn recursive(&mut self, recursive: bool) -> &mut Self {
                self.0.recursive(recursive);
                self
            }
        }

        pub trait DirBuilderExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
        }

        impl DirBuilderExt for DirBuilder {
            fn mode(&mut self, _: u32) -> &mut Self {
                self
            }
        }

        #[derive(Debug)]
        pub struct OpenOptions(fs::OpenOptions);

        impl Default for OpenOptions {
            fn default() -> Self {
                Self::new()
            }
        }

        impl OpenOptions {
            pub fn new() -> Self {
                Self(fs::OpenOptions::new())
            }

            pub fn read(&mut self, read: bool) -> &mut Self {
                self.0.read(read);
                self
            }

            pub fn write(&mut self, write: bool) -> &mut Self {
                self.0.write(write);
                self
            }

            pub fn create_new(&mut self, create_new: bool) -> &mut Self {
                self.0.create_new(create_new);
                self
            }
        }

        pub trait OpenOptionsExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
            fn share_mode(&mut self, share: u32) -> &mut Self;
            fn access_mode(&mut self, access: u32) -> &mut Self;
            fn custom_flags(&mut self, flags: i32) -> &mut Self;
        }

        impl OpenOptionsExt for OpenOptions {
            fn mode(&mut self, _: u32) -> &mut Self {
                self
            }

            fn share_mode(&mut self, _: u32) -> &mut Self {
                self
            }

            fn access_mode(&mut self, _: u32) -> &mut Self {
                self
            }

            fn custom_flags(&mut self, _: i32) -> &mut Self {
                self
            }
        }

        pub trait MetadataExt {
            fn dev(&self) -> u64;
            fn ino(&self) -> u64;
        }

        impl MetadataExt for Metadata {
            fn dev(&self) -> u64 {
                0
            }

            fn ino(&self) -> u64 {
                0
            }
        }
    }

    pub mod time {
        pub use std::time::SystemTime;
    }
}

pub mod cap_fs_ext {
    use super::cap_std::fs::{Dir, OpenOptions};
    use std::io;
    use std::path::Path;

    #[derive(Clone, Copy, Debug)]
    pub enum FollowSymlinks {
        No,
        Yes,
    }

    pub trait OpenOptionsFollowExt {
        fn follow(&mut self, follow: FollowSymlinks) -> &mut Self;
    }

    impl OpenOptionsFollowExt for OpenOptions {
        fn follow(&mut self, _: FollowSymlinks) -> &mut Self {
            self
        }
    }

    pub trait DirExt {
        fn open_dir_nofollow(&self, name: impl AsRef<Path>) -> io::Result<Dir>;
    }

    impl DirExt for Dir {
        fn open_dir_nofollow(&self, name: impl AsRef<Path>) -> io::Result<Dir> {
            let path = self.path().join(name);
            if std::fs::metadata(&path)?.is_dir() {
                Ok(Dir::open_ambient_dir(
                    &path,
                    super::cap_std::ambient_authority(),
                )?)
            } else {
                Err(io::Error::from(io::ErrorKind::NotADirectory))
            }
        }
    }

    pub use super::cap_std::fs::MetadataExt;
}

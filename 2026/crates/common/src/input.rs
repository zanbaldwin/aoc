use std::borrow::Cow;
use std::fs;
use std::io::{BufRead, Cursor, Result as IoResult};
use std::path::{Path, PathBuf};

pub trait Input {
    fn into_buffer(self) -> impl BufRead;
    fn into_string(self) -> String;
    fn as_str(&self) -> &str;
}

pub struct RawInput<'a> {
    contents: Cow<'a, str>,
}
impl<'a> RawInput<'a> {
    pub fn new(s: impl Into<Cow<'a, str>>) -> Self {
        Self { contents: s.into() }
    }
}
impl Input for RawInput<'_> {
    fn into_buffer(self) -> impl BufRead {
        Cursor::new(match self.contents {
            Cow::Borrowed(s) => Cow::Borrowed(s.as_bytes()),
            Cow::Owned(s) => Cow::Owned(s.into_bytes()),
        })
    }

    fn into_string(self) -> String {
        self.contents.into_owned()
    }

    fn as_str(&self) -> &str {
        &self.contents
    }
}

pub struct FileInput {
    path: PathBuf,
    contents: String,
}
impl FileInput {
    pub fn open(path: impl AsRef<Path>) -> IoResult<Self> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path)?;
        let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        Ok(Self { path, contents })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
impl Input for FileInput {
    fn into_buffer(self) -> impl BufRead {
        Cursor::new(self.contents.into_bytes())
    }

    fn into_string(self) -> String {
        self.contents
    }

    fn as_str(&self) -> &str {
        &self.contents
    }
}

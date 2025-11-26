use std::fs::File;
use std::io::Read;
use std::io::Write;
use std::process::Stdio;

pub struct IO {
    pub stdout: Writer,
    pub stderr: Writer,
    pub stdin: Reader,
}

pub struct Reader {
    file: File,
}

impl Reader {
    /// Creates a new Reader wrapping the given file
    pub fn new(file: File) -> Self {
        Self { file }
    }

    /// Consumes the Reader and returns the underlying File
    pub fn into_inner(self) -> File {
        self.file
    }

    /// Gets a reference to the underlying File
    pub fn get_ref(&self) -> &File {
        &self.file
    }

    /// Gets a mutable reference to the underlying File
    pub fn get_mut(&mut self) -> &mut File {
        &mut self.file
    }
}

// Conversions to Stdio for use with std::process::Command
impl From<Writer> for Stdio {
    fn from(writer: Writer) -> Self {
        Stdio::from(writer.file)
    }
}

impl From<Reader> for Stdio {
    fn from(reader: Reader) -> Self {
        Stdio::from(reader.file)
    }
}

// Could not find equivalent way to do struct embed like go, implement the reader with proxy data
// here.
impl Read for Reader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.file.read(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [std::io::IoSliceMut<'_>]) -> std::io::Result<usize> {
        self.file.read_vectored(bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> std::io::Result<usize> {
        self.file.read_to_end(buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> std::io::Result<usize> {
        self.file.read_to_string(buf)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> std::io::Result<()> {
        self.file.read_exact(buf)
    }

    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }
}

pub struct Writer {
    file: File,
}

impl Writer {
    /// Creates a new Writer wrapping the given file
    pub fn new(file: File) -> Self {
        Self { file }
    }

    /// Consumes the Writer and returns the underlying File
    pub fn into_inner(self) -> File {
        self.file
    }

    /// Gets a reference to the underlying File
    pub fn get_ref(&self) -> &File {
        &self.file
    }

    /// Gets a mutable reference to the underlying File
    pub fn get_mut(&mut self) -> &mut File {
        &mut self.file
    }
}

impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.file.write(buf)
    }

    fn write_vectored(&mut self, bufs: &[std::io::IoSlice<'_>]) -> std::io::Result<usize> {
        self.file.write_vectored(bufs)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        self.file.write_all(buf)
    }

    fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
        self.file.write_fmt(args)
    }

    fn by_ref(&mut self) -> &mut Self
    where
        Self: Sized,
    {
        self
    }
}

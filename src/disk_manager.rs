use std::io::{Read, Seek, SeekFrom, Write};
use crate::page::Page;

pub struct DiskManager {
    file: std::fs::File,
}

impl DiskManager {
    pub fn new(path: &std::path::PathBuf) -> std::io::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Ok(Self {
            file: std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(path)?
        })
    }

    pub fn get_page_count(&self) -> std::io::Result<u64> {
        let file_size = self.file.metadata()?.len();
        Ok(file_size.div_ceil(Page::PAGE_SIZE as u64))
    }

    pub fn read_page(&self, page_no: u64) -> std::io::Result<Page> {
        let mut bytes = [0u8; Page::PAGE_SIZE];
        let mut file = &self.file;
        file.seek(SeekFrom::Start(page_no * Page::PAGE_SIZE as u64))?;
        file.read_exact(&mut bytes)?;
        let page = Page::from_data(bytes);
        Ok(page)
    }

    pub fn write_page(&mut self, page_no: u64, page: &Page) -> std::io::Result<()>{
        self.file.seek(SeekFrom::Start(page_no * Page::PAGE_SIZE as u64))?;
        self.file.write_all(page.get_data())?;
        Ok(())
    }
}

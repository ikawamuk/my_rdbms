pub struct Page {
    data: [u8; Page::PAGE_SIZE],
}

impl Page {
    pub const PAGE_SIZE: usize = 4096;
    pub const HEADER_SIZE: usize = 4;

    pub fn new(data: [u8; Page::PAGE_SIZE]) -> Self {
        Self {
            data: data,
        }
    }

    pub fn get_data(&self) -> &[u8; Page::PAGE_SIZE] {
        &self.data
    }
}

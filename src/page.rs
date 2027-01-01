use crate::record::Record;

pub struct Page {
    data: [u8; Page::PAGE_SIZE],
}

impl Page {
    pub const PAGE_SIZE: usize = 4096;
    pub const HEADER_SIZE: usize = 4;
    pub const LINE_POINTER_SIZE: usize = 4;

    pub const LP_UNUSED: u32 = 0;
    pub const LP_NORMAL: u32 = 1;
    pub const LP_DEAD: u32 = 3;

    pub const OFFSET_MASK: u32 = 0x7FFF;
    pub const FLAGS_MASK: u32 = 0x3;
    pub const LENGTH_MASK: u32 = 0x7FFF;

    pub fn new() -> Self {
        let mut page = Self { data: [0u8; Page::PAGE_SIZE] };
        page.set_lower(Page::HEADER_SIZE);
        page.set_upper(Page::PAGE_SIZE);
        page
    }

    pub fn insert_record(&mut self, record: Record) -> u64 {
        let record_bytes = record.serialize();
        let required_space = record.get_serialize_size();

        let new_upper = self.get_upper() - required_space;
        self.set_upper(new_upper);
        self.data[new_upper..new_upper + record_bytes.len()]
            .copy_from_slice(&record_bytes);
        self.set_line_pointer(0, new_upper, Page::LP_NORMAL, required_space);
        0
    }

    pub fn delete_record(&mut self, lp_index: u64) -> bool {
        let lp = self.get_line_pointer(lp_index);
        if Page::lp_flags(lp) == Page::LP_NORMAL {
            self.set_line_pointer(lp_index,
                Page::lp_offset(lp) as usize,
                Page::lp_offset(lp),
                Page::lp_length(lp) as usize
            );
            return true
        }
        false
    }

    pub fn update_record(&mut self, old_lp_index: u64, record: Record) -> Option<u64> {
        let old_lp = self.get_line_pointer(old_lp_index);
        if Page::lp_flags(old_lp) != Page::LP_NORMAL {
            return None;
        }
        self.delete_record(old_lp_index);
        Some(self.insert_record(record))
    }

    pub fn get_record(&self, lp_index: u64) -> std::io::Result<Record> {
        let line_pointer = self.get_line_pointer(lp_index);
        let offset = Page::lp_offset(line_pointer) as usize;
        let length = Page::lp_length(line_pointer) as usize;
        let mut data = &self.data[offset..offset + length];
        Record::deserialize(&mut data)
    }

    pub fn from_data(data: [u8; Page::PAGE_SIZE]) -> Self {
        Self { data }
    }

    pub fn get_data(&self) -> &[u8; Page::PAGE_SIZE] {
        &self.data
    }

    pub fn get_line_pointer_count(&self) -> usize {
        (self.get_lower() - Page::HEADER_SIZE) / Page::LINE_POINTER_SIZE
    }

    pub fn get_line_pointer(&self, lp_index: u64) -> u32 {
        let offset = Page::HEADER_SIZE + (lp_index as usize) * Page::LINE_POINTER_SIZE;
        u32::from_be_bytes(
            (&self.data[offset..offset + Page::LINE_POINTER_SIZE])
                .try_into()
                .unwrap()
        )
    }

    pub fn set_line_pointer(&mut self, lp_index: u64, offset: usize, flags: u32, length: usize) {
        let lp = (offset as u32 & Page::OFFSET_MASK)
                    | ((flags & Page::FLAGS_MASK) << 15)
                    | ((length as u32 & Page::LENGTH_MASK) << 17);
        let pos = Self::HEADER_SIZE + (lp_index as usize) * Page::LINE_POINTER_SIZE;
        self.data[pos..pos + Page::LINE_POINTER_SIZE]
            .copy_from_slice(&lp.to_be_bytes());
    }

    pub fn lp_offset(line_pointer: u32) -> u32 {
        line_pointer & Page::OFFSET_MASK
    }

    pub fn lp_flags(line_pointer: u32) -> u32 {
        (line_pointer >> 15) & Page::FLAGS_MASK
    }

    pub fn lp_length(line_pointer: u32) -> u32 {
        (line_pointer >> 17) & Page::LENGTH_MASK
    }

    pub fn set_lower(&mut self, lower: usize) {
        self.data[0..2].copy_from_slice(&(lower as u16).to_be_bytes());
    }

    pub fn get_lower(&self) -> usize {
        u16::from_be_bytes([self.data[0], self.data[1]]) as usize
    }

    pub fn set_upper(&mut self, upper: usize) {
        self.data[2..4].copy_from_slice(&(upper as u16).to_be_bytes());
    }

    pub fn get_upper(&self) -> usize {
        u16::from_be_bytes([self.data[2], self.data[3]]) as usize
    }
}

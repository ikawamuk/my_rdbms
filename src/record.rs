use std::io::{Read};


pub struct Record {
    pub(crate) key: String,
    pub(crate) value: String
}

impl Record {
    pub fn new(key: String, value: String) -> Self {
        Self { key, value }
    }

    pub fn serialize(&self) -> Vec<u8> {
        let key_bytes = self.key.as_bytes();
        let val_bytes = self.value.as_bytes();

        let mut bytes = Vec::with_capacity(self.get_serialize_size());
        bytes.extend_from_slice(&(key_bytes.len() as u16).to_be_bytes());
        bytes.extend_from_slice(key_bytes);
        bytes.extend_from_slice(&(val_bytes.len() as u16).to_be_bytes());
        bytes.extend_from_slice(val_bytes);
        bytes
    }

    pub fn deserialize(buffer: &mut &[u8]) -> std::io::Result<Record> {
        let mut len_buf = [0u8; 2];
        buffer.read_exact(&mut len_buf)?;
        let key_len = u16::from_be_bytes(len_buf) as usize;
        let mut key_bytes: Vec<u8> = vec![0u8; key_len];
        buffer.read_exact(&mut key_bytes)?;
        let key = String::from_utf8(key_bytes)
            .map_err(std::io::Error::other)?;

        buffer.read_exact(&mut len_buf)?;
        let val_len = u16::from_be_bytes(len_buf) as usize;
        let mut val_bytes: Vec<u8> = vec![0u8; val_len];
        buffer.read_exact(&mut val_bytes)?;
        let value = String::from_utf8(val_bytes)
            .map_err(std::io::Error::other)?;

        Ok(Record { key, value })
    }

    pub fn get_serialize_size(&self) -> usize {
        2 + self.key.as_bytes().len() + 2 + self.value.as_bytes().len()
    }
}


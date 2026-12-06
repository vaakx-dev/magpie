use std::io::{self, Write};

use flate2::{Compression, write::DeflateEncoder};

const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
const CENTRAL_DIRECTORY_SIGNATURE: u32 = 0x0201_4b50;
const END_OF_CENTRAL_DIRECTORY_SIGNATURE: u32 = 0x0605_4b50;
const VERSION_DEFLATE: u16 = 20;
const UTF8_FLAG: u16 = 0x0800;
const METHOD_DEFLATE: u16 = 8;
const DETERMINISTIC_DOS_TIME: u16 = 0;
const DETERMINISTIC_DOS_DATE: u16 = 0x0021;

pub struct Entry<'a> {
    pub name: &'a str,
    pub data: &'a [u8],
}

struct WrittenEntry {
    name: Vec<u8>,
    crc32: u32,
    compressed_len: u32,
    uncompressed_len: u32,
    local_offset: u32,
}

fn to_u16(value: usize) -> io::Result<u16> {
    u16::try_from(value)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "zip limit exceeded"))
}

fn to_u32(value: usize) -> io::Result<u32> {
    u32::try_from(value)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "zip limit exceeded"))
}

fn deflate(data: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data)?;
    encoder.finish()
}

fn write_local_header(output: &mut Vec<u8>, entry: &WrittenEntry) -> io::Result<()> {
    let name_len = to_u16(entry.name.len())?;
    output.extend_from_slice(&LOCAL_FILE_HEADER_SIGNATURE.to_le_bytes());
    output.extend_from_slice(&VERSION_DEFLATE.to_le_bytes());
    output.extend_from_slice(&UTF8_FLAG.to_le_bytes());
    output.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
    output.extend_from_slice(&DETERMINISTIC_DOS_TIME.to_le_bytes());
    output.extend_from_slice(&DETERMINISTIC_DOS_DATE.to_le_bytes());
    output.extend_from_slice(&entry.crc32.to_le_bytes());
    output.extend_from_slice(&entry.compressed_len.to_le_bytes());
    output.extend_from_slice(&entry.uncompressed_len.to_le_bytes());
    output.extend_from_slice(&name_len.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&entry.name);
    Ok(())
}

fn write_central_header(output: &mut Vec<u8>, entry: &WrittenEntry) -> io::Result<()> {
    let name_len = to_u16(entry.name.len())?;
    output.extend_from_slice(&CENTRAL_DIRECTORY_SIGNATURE.to_le_bytes());
    output.extend_from_slice(&VERSION_DEFLATE.to_le_bytes());
    output.extend_from_slice(&VERSION_DEFLATE.to_le_bytes());
    output.extend_from_slice(&UTF8_FLAG.to_le_bytes());
    output.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
    output.extend_from_slice(&DETERMINISTIC_DOS_TIME.to_le_bytes());
    output.extend_from_slice(&DETERMINISTIC_DOS_DATE.to_le_bytes());
    output.extend_from_slice(&entry.crc32.to_le_bytes());
    output.extend_from_slice(&entry.compressed_len.to_le_bytes());
    output.extend_from_slice(&entry.uncompressed_len.to_le_bytes());
    output.extend_from_slice(&name_len.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&0u32.to_le_bytes());
    output.extend_from_slice(&entry.local_offset.to_le_bytes());
    output.extend_from_slice(&entry.name);
    Ok(())
}

fn write_end_record(
    output: &mut Vec<u8>,
    entry_count: u16,
    central_size: u32,
    central_offset: u32,
) {
    output.extend_from_slice(&END_OF_CENTRAL_DIRECTORY_SIGNATURE.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&entry_count.to_le_bytes());
    output.extend_from_slice(&entry_count.to_le_bytes());
    output.extend_from_slice(&central_size.to_le_bytes());
    output.extend_from_slice(&central_offset.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
}

pub fn archive(entries: &[Entry<'_>]) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut written = Vec::with_capacity(entries.len());

    for entry in entries {
        let compressed = deflate(entry.data)?;
        let record = WrittenEntry {
            name: entry.name.as_bytes().to_vec(),
            crc32: crc32fast::hash(entry.data),
            compressed_len: to_u32(compressed.len())?,
            uncompressed_len: to_u32(entry.data.len())?,
            local_offset: to_u32(output.len())?,
        };
        write_local_header(&mut output, &record)?;
        output.extend_from_slice(&compressed);
        written.push(record);
    }

    let central_offset = to_u32(output.len())?;
    for record in &written {
        write_central_header(&mut output, record)?;
    }
    let central_size = to_u32(output.len() - central_offset as usize)?;
    let entry_count = to_u16(written.len())?;
    write_end_record(&mut output, entry_count, central_size, central_offset);

    Ok(output)
}

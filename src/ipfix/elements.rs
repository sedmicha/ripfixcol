use serde::Deserialize;
use std::fs::read_to_string;

#[derive(Deserialize, Debug, Clone, Copy)]
pub enum DataType {
    #[serde(rename = "unsigned8")]
    Unsigned8,
    #[serde(rename = "unsigned16")]
    Unsigned16,
    #[serde(rename = "unsigned32")]
    Unsigned32,
    #[serde(rename = "unsigned64")]
    Unsigned64,
    #[serde(rename = "unsigned256")]
    Unsigned256,
    #[serde(rename = "signed8")]
    Signed8,
    #[serde(rename = "signed16")]
    Signed16,
    #[serde(rename = "signed32")]
    Signed32,
    #[serde(rename = "signed64")]
    Signed64,
    #[serde(rename = "float64")]
    Float64,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "ipv4Address")]
    Ipv4Address,
    #[serde(rename = "ipv6Address")]
    Ipv6Address,
    #[serde(rename = "macAddress")]
    MacAddress,
    #[serde(rename = "dateTimeNanoseconds")]
    DateTimeNanoseconds,
    #[serde(rename = "dateTimeMicroseconds")]
    DateTimeMicroseconds,
    #[serde(rename = "dateTimeMilliseconds")]
    DateTimeMilliseconds,
    #[serde(rename = "dateTimeSeconds")]
    DateTimeSeconds,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "octetArray")]
    OctetArray,
    #[serde(rename = "basicList")]
    BasicList,
    #[serde(rename = "subTemplateList")]
    SubTemplateList,
    #[serde(rename = "subTemplateMultiList")]
    SubTemplateMultiList,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Element {
    #[serde(rename = "elementID")]
    pub id: u16,
    pub name: String,
    #[serde(rename = "abstractDataType")]
    pub data_type: DataType,
    #[serde(rename = "dataTypeSemantics")]
    pub semantics: String,
    pub units: String,
}

#[derive(Debug)]
pub struct ElementsManager {
    elements: Vec<Element>,
}

pub fn load_elements(file_name: &str) -> ElementsManager {
    let str = read_to_string(file_name).unwrap();
    let mut elements: Vec<Element> = serde_yaml::from_str(&str).unwrap();
    elements.sort_by_key(|item| item.id);
    ElementsManager { elements }
}

impl ElementsManager {
    pub fn lookup(&self, en: u32, id: u16) -> Option<&Element> {
        if en != 0 {
            None
        } else {
            match self.elements.binary_search_by_key(&id, |item| item.id) {
                Result::Ok(idx) => Some(&self.elements[idx]),
                Result::Err(_) => None,
            }
        }
    }
}

#[derive(Debug)]
pub enum Value<'a> {
    Unsigned8(u8),
    Unsigned16(u16),
    Unsigned32(u32),
    Unsigned64(u64),
    Unsigned256(()),
    Signed8(i8),
    Signed16(i16),
    Signed32(i32),
    Signed64(i64),
    Float64(f64),
    Boolean(bool),
    Ipv4Address(&'a [u8; 4]),
    Ipv6Address(&'a [u8; 16]),
    MacAddress(&'a [u8; 6]),
    DateTimeNanoseconds(u64),
    DateTimeMicroseconds(u64),
    DateTimeMilliseconds(u64),
    DateTimeSeconds(u32),
    String(&'a str),
    OctetArray(&'a [u8]),
    BasicList(()),
    SubTemplateList(()),
    SubTemplateMultiList(()),
}

impl DataType {
    pub const fn reader(&self) -> (fn(field_size: u16, data: &[u8]) -> (Value, &[u8])) {
        match self {
            DataType::Unsigned8 => read_u8,
            DataType::Unsigned16 => read_u16,
            DataType::Unsigned32 => read_u32,
            DataType::Unsigned64 => read_u64,
            DataType::Unsigned256 => todo!(),
            DataType::Signed8 => read_i8,
            DataType::Signed16 => read_i16,
            DataType::Signed32 => read_i32,
            DataType::Signed64 => read_i64,
            DataType::Float64 => todo!(),
            DataType::Boolean => read_boolean,
            DataType::Ipv4Address => read_ipv4,
            DataType::Ipv6Address => read_ipv6,
            DataType::MacAddress => read_mac,
            DataType::DateTimeNanoseconds => read_datetime_nanosecs,
            DataType::DateTimeMicroseconds => read_datetime_microsecs,
            DataType::DateTimeMilliseconds => read_datetime_millisecs,
            DataType::DateTimeSeconds => read_datetime_secs,
            DataType::String => todo!(),
            DataType::OctetArray => todo!(),
            DataType::BasicList => todo!(),
            DataType::SubTemplateList => todo!(),
            DataType::SubTemplateMultiList => todo!(),
        }
    }
}

fn read_boolean(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 1);
    assert!(data[0] == 1 || data[0] == 2);
    (Value::Boolean(data[0] == 1), &data[1..])
}

fn read_u8(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 1);
    (Value::Unsigned8(data[0]), &data[1..])
}

fn read_u16(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 2);
    let mut bytes = [0u8; 2];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::Unsigned16(u16::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_u32(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 4);
    let mut bytes = [0u8; 4];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::Unsigned32(u32::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_u64(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 8);
    let mut bytes = [0u8; 8];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::Unsigned64(u64::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_i8(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 1);
    (Value::Signed8(i8::from_be_bytes([data[0]])), &data[1..])
}

fn read_i16(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 2);
    let mut bytes = [0u8; 2];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::Signed16(i16::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_i32(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 4);
    let mut bytes = [0u8; 4];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::Signed32(i32::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_i64(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 8);
    let mut bytes = [0u8; 8];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::Signed64(i64::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_ipv4(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 4);
    (
        Value::Ipv4Address(data[..4].try_into().unwrap()),
        &data[4..],
    )
}

fn read_ipv6(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 16);
    (
        Value::Ipv6Address(data[..16].try_into().unwrap()),
        &data[16..],
    )
}

fn read_mac(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 6);
    (Value::MacAddress(data[..6].try_into().unwrap()), &data[6..])
}

fn read_datetime_secs(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 4);
    let mut bytes = [0u8; 4];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::DateTimeSeconds(u32::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

fn read_datetime_millisecs(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size >= 1 && field_size <= 8);
    let mut bytes = [0u8; 8];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::DateTimeMilliseconds(u64::from_be_bytes(bytes)),
        &data[field_size as usize..],
    )
}

/// Time difference between NTP and UNIX epoch in seconds
///
/// NTP epoch (1 January 1900, 00:00h) vs. UNIX epoch (1 January 1970 00:00h)
/// i.e. ((70 years * 365 days) + 17 leap-years) * 86400 seconds per day
const NTP_UNIX_EPOCH_DIFF: u64 = 2_208_988_800;

fn read_datetime_microsecs(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 8);

    let mut secs_part = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as u64;
    secs_part -= NTP_UNIX_EPOCH_DIFF;

    let mut frac_part = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as u64;
    frac_part &= 0xFFFF_F800; // Make sure that last 11 bits are zeros
    frac_part *= 1_000_000_000;
    frac_part >>= 31; // Instead of 32, shift only 31 times
    if (frac_part & 0x1 > 0) {
        // If the last digit is odd, increment the number
        frac_part += 1;
    }
    frac_part = frac_part >> 1; // Perform the last shift

    let result = secs_part * 1_000_000 + frac_part / 1_000;

    let mut bytes = [0u8; 4];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::DateTimeMicroseconds(result),
        &data[field_size as usize..],
    )
}

fn read_datetime_nanosecs(field_size: u16, data: &[u8]) -> (Value, &[u8]) {
    assert!(field_size == 8);

    let mut secs_part = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as u64;
    secs_part -= NTP_UNIX_EPOCH_DIFF;

    let mut frac_part = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as u64;
    frac_part *= 1_000_000_000;
    frac_part >>= 31; // Instead of 32, shift only 31 times
    if (frac_part & 0x1 > 0) {
        // If the last digit is odd, increment the number
        frac_part += 1;
    }
    frac_part = frac_part >> 1; // Perform the last shift

    let result = secs_part * 1_000_000_000 + frac_part;

    let mut bytes = [0u8; 4];
    bytes[..field_size as usize].copy_from_slice(&data[..field_size as usize]);
    (
        Value::DateTimeNanoseconds(result),
        &data[field_size as usize..],
    )
}

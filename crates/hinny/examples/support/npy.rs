/// Reads a float32, C-order .npy matrix: its values and how many columns it has.
pub fn read_npy(path: &str) -> (Vec<f32>, usize) {
    let bytes = std::fs::read(path).expect("read .npy");
    assert_eq!(&bytes[..6], b"\x93NUMPY", "not a .npy file");
    let (header_len, start) = if bytes[6] == 1 { (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10) } else { (u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize, 12) };
    let header = std::str::from_utf8(&bytes[start..start + header_len]).unwrap();
    assert!(header.contains("'<f4'") && header.contains("'fortran_order': False"), "float32, C order only: {header}");
    let shape = &header[header.find("'shape': (").unwrap() + 10..];
    let dims: usize = shape.split(',').nth(1).unwrap().trim().trim_end_matches(')').parse().unwrap();
    let data = bytes[start + header_len..].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    (data, dims)
}

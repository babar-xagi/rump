pub(crate) fn u16le(v: &mut Vec<u8>, x: usize) {
    v.extend(u16::try_from(x).unwrap().to_le_bytes())
}
pub(crate) fn put(v: &mut Vec<u8>, x: usize) {
    v.extend(u32::try_from(x).unwrap().to_le_bytes())
}
pub(crate) fn patch(v: &mut [u8], at: usize, x: usize) {
    v[at..at + 4].copy_from_slice(&u32::try_from(x).unwrap().to_le_bytes())
}
pub(crate) fn pad(v: &mut Vec<u8>) {
    while !v.len().is_multiple_of(4) {
        v.push(0)
    }
}

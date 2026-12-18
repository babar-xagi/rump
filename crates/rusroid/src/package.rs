// Two uncompressed, four-byte-aligned ZIP entries and an optional v2 signing block.
use crate::{
    hash::{crc, sha},
    patch, put, sign, u16le,
};
use std::io;
fn entry(local: &mut Vec<u8>, dir: &mut Vec<u8>, name: &str, bytes: &[u8]) {
    let start = local.len();
    // Android alignment field (ID 0xd935), including two bytes for alignment.
    let extra = 6 + (4 - (start + 30 + name.len() + 6) % 4) % 4;
    let mut hdr = vec![];
    for x in [20, 0, 0, 0, 33] {
        u16le(&mut hdr, x)
    }
    for x in [crc(bytes) as usize, bytes.len(), bytes.len()] {
        put(&mut hdr, x)
    }
    u16le(&mut hdr, name.len());
    put(local, 0x04034b50);
    local.extend(&hdr);
    u16le(local, extra);
    local.extend(name.as_bytes());
    u16le(local, 0xd935);
    u16le(local, extra - 4);
    u16le(local, 4);
    local.resize(local.len() + extra - 6, 0);
    local.extend(bytes);
    put(dir, 0x02014b50);
    u16le(dir, 20);
    dir.extend(hdr);
    dir.extend([0; 12]);
    put(dir, start);
    dir.extend(name.as_bytes());
}
fn lp(data: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    put(&mut out, data.len());
    out.extend(data);
    out
}
fn record(data: &[u8]) -> Vec<u8> {
    lp(&lp(&[0x0103u32.to_le_bytes().to_vec(), lp(data)].concat()))
}
fn block(parts: [&[u8]; 3]) -> io::Result<Vec<u8>> {
    let mut chunks = vec![];
    for part in parts {
        for ch in part.chunks(1 << 20) {
            let mut x = vec![0xa5];
            x.extend(lp(ch));
            chunks.extend(sha(&x))
        }
    }
    let mut data = vec![0x5a];
    put(&mut data, chunks.len() / 32);
    data.extend(chunks);
    let digest = record(&sha(&data));
    let key = sign::Demo::generate()?;
    let (cert, pubkey) = key.identity();
    let signed = [digest, lp(&lp(&cert)), lp(&[])].concat();
    let signer = [lp(&signed), record(&key.signature(&signed)), lp(&pubkey)].concat();
    let value = lp(&lp(&signer));
    let size = ((value.len() + 36) as u64).to_le_bytes();
    let mut v = size.to_vec();
    v.extend(((value.len() + 4) as u64).to_le_bytes());
    put(&mut v, 0x7109871a);
    v.extend(value);
    v.extend(size);
    v.extend(b"APK Sig Block 42");
    Ok(v)
}
fn sections(xml: &[u8], dex: &[u8]) -> [Vec<u8>; 3] {
    let mut out = vec![];
    let mut dir = vec![];
    entry(&mut out, &mut dir, "AndroidManifest.xml", xml);
    entry(&mut out, &mut dir, "classes.dex", dex);
    let mut end = vec![];
    put(&mut end, 0x06054b50);
    for x in [0, 0, 2, 2] {
        u16le(&mut end, x)
    }
    put(&mut end, dir.len());
    put(&mut end, out.len());
    u16le(&mut end, 0);
    [out, dir, end]
}

pub fn unsigned(xml: &[u8], dex: &[u8]) -> Vec<u8> {
    sections(xml, dex).concat()
}

pub fn demo(xml: &[u8], dex: &[u8]) -> io::Result<Vec<u8>> {
    let [mut out, dir, mut end] = sections(xml, dex);
    let sig = block([&out, &dir, &end])?;
    out.extend(sig);
    patch(&mut end, 16, out.len());
    out.extend(dir);
    out.extend(end);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn word(v: &[u8], at: usize) -> usize {
        u32::from_le_bytes(v[at..at + 4].try_into().unwrap()) as usize
    }
    fn half(v: &[u8], at: usize) -> usize {
        u16::from_le_bytes(v[at..at + 2].try_into().unwrap()) as usize
    }
    #[test]
    fn zip_offsets_and_payloads() {
        let xml = b"dummy manifest";
        let dex = b"dummy dex";
        let v = unsigned(xml, dex);
        let e = v.len() - 22;
        assert_eq!(word(&v, e), 0x06054b50);
        let mut d = word(&v, e + 16);
        assert_eq!(d + word(&v, e + 12), e);
        for data in [&xml[..], &dex[..]] {
            assert_eq!(word(&v, d), 0x02014b50);
            let l = word(&v, d + 42);
            assert_eq!(word(&v, l), 0x04034b50);
            let start = l + 30 + half(&v, l + 26) + half(&v, l + 28);
            assert_eq!(start % 4, 0);
            assert_eq!(&v[start..start + word(&v, l + 18)], data);
            d += 46 + half(&v, d + 28)
        }
        assert_eq!(d, e)
    }
    #[test]
    #[cfg(target_os = "linux")]
    fn temporary_signature() {
        let v = demo(b"xml", b"dex").unwrap();
        let d = word(&v, v.len() - 6);
        assert_eq!(&v[d - 16..d], b"APK Sig Block 42");
        let start = d - word(&v, d - 24) - 8;
        assert_eq!(word(&v, start + 16), 0x7109871a)
    }
}

// Android binary XML. The first string slots match the framework attribute map.
use crate::{pad, patch, put, u16le, Model};
const NONE: usize = 0xffffffff;
fn chunk(v: &mut Vec<u8>, ty: usize, h: usize, n: usize) {
    u16le(v, ty);
    u16le(v, h);
    put(v, n)
}
fn node(v: &mut Vec<u8>, ty: usize, n: usize, a: usize, b: usize) {
    chunk(v, ty, 16, n);
    for x in [1, NONE, a, b] {
        put(v, x)
    }
}
fn open(v: &mut Vec<u8>, tag: usize, attrs: &[(usize, usize, usize)]) {
    node(v, 0x102, 36 + 20 * attrs.len(), NONE, tag);
    for x in [20, 20, attrs.len(), 0, 0, 0] {
        u16le(v, x)
    }
    for &(name, kind, value) in attrs {
        for x in [
            if name == 8 { NONE } else { 7 },
            name,
            if kind == 3 { value } else { NONE },
            8 | (kind << 24),
            value,
        ] {
            put(v, x)
        }
    }
}
fn close(v: &mut Vec<u8>, tag: usize) {
    node(v, 0x103, 24, NONE, tag)
}
pub fn build(s: &Model) -> Vec<u8> {
    let strings = [
        "label",
        "name",
        "exported",
        "minSdkVersion",
        "versionCode",
        "targetSdkVersion",
        "android",
        "http://schemas.android.com/apk/res/android",
        "package",
        "manifest",
        "uses-sdk",
        "application",
        "activity",
        "intent-filter",
        "action",
        "category",
        &s.package,
        &s.title,
        ".MainActivity",
        "android.intent.action.MAIN",
        "android.intent.category.LAUNCHER",
    ];
    let mut v = vec![];
    chunk(&mut v, 3, 8, 0);
    let mut data = vec![];
    let mut offsets = vec![];
    for t in strings {
        put(&mut offsets, data.len());
        u16le(&mut data, t.encode_utf16().count());
        for c in t.encode_utf16() {
            u16le(&mut data, c as usize)
        }
        u16le(&mut data, 0)
    }
    pad(&mut data);
    let start = 28 + offsets.len();
    chunk(&mut v, 1, 28, start + data.len());
    for x in [strings.len(), 0, 0, start, 0] {
        put(&mut v, x)
    }
    v.extend(offsets);
    v.extend(data);
    chunk(&mut v, 0x180, 8, 32);
    for id in [
        0x01010001, 0x01010003, 0x01010010, 0x0101020c, 0x0101021b, 0x01010270,
    ] {
        put(&mut v, id)
    }
    node(&mut v, 0x100, 24, 6, 7);
    open(&mut v, 9, &[(4, 16, 1), (8, 3, 16)]);
    open(&mut v, 10, &[(3, 16, 24), (5, 16, 35)]);
    close(&mut v, 10);
    open(&mut v, 11, &[(0, 3, 17)]);
    open(&mut v, 12, &[(1, 3, 18), (2, 18, NONE)]);
    open(&mut v, 13, &[]);
    open(&mut v, 14, &[(1, 3, 19)]);
    close(&mut v, 14);
    open(&mut v, 15, &[(1, 3, 20)]);
    close(&mut v, 15);
    for tag in [13, 12, 11, 9] {
        close(&mut v, tag)
    }
    node(&mut v, 0x101, 24, 6, 7);
    let n = v.len();
    patch(&mut v, 4, n);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn balanced() {
        let v = build(&crate::sample());
        let field = |i: usize| u32::from_le_bytes(v[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!(field(4), v.len());
        let mut stack = vec![];
        let mut at = 8;
        while at < v.len() {
            let n = field(at + 4);
            assert!(n >= 8 && n % 4 == 0);
            match field(at) & 0xffff {
                0x102 => stack.push(field(at + 20)),
                0x103 => assert_eq!(stack.pop(), Some(field(at + 20))),
                _ => (),
            }
            at += n
        }
        assert_eq!(at, v.len());
        assert!(stack.is_empty())
    }
}

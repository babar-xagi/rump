// A small DEX 035 assembler. All tables are sorted before instruction emission.
use crate::{hash, model::Widget, pad, patch, put, u16le, Action, Model};
const ACT: &str = "Landroid/app/Activity;";
const CTX: &str = "Landroid/content/Context;";
const VIEW: &str = "Landroid/view/View;";
const GROUP: &str = "Landroid/view/ViewGroup;";
const BUNDLE: &str = "Landroid/os/Bundle;";
const CLICK: &str = "Landroid/view/View$OnClickListener;";
const COL: &str = "Landroid/widget/LinearLayout;";
const SCROLL: &str = "Landroid/widget/ScrollView;";
const TEXT: &str = "Landroid/widget/TextView;";
const BUTTON: &str = "Landroid/widget/Button;";
const SEQ: &str = "Ljava/lang/CharSequence;";
const STR: &str = "Ljava/lang/String;";
fn leb(v: &mut Vec<u8>, mut x: usize) {
    while x >= 128 {
        v.push((x as u8) | 128);
        x >>= 7
    }
    v.push(x as u8)
}
fn mutf(v: &mut Vec<u8>, s: &str) {
    leb(v, s.encode_utf16().count());
    for c in s.encode_utf16() {
        let b = c as u8;
        match c {
            1..=127 => v.push(b),
            0..=2047 => v.extend([192 | (c >> 6) as u8, 128 | (b & 63)]),
            _ => v.extend([
                224 | (c >> 12) as u8,
                128 | ((c >> 6) as u8 & 63),
                128 | (b & 63),
            ]),
        }
    }
    v.push(0)
}
fn index<T: PartialEq>(v: &[T], x: T) -> usize {
    v.iter().position(|a| *a == x).unwrap()
}
fn write_list(v: &mut Vec<u8>, list: &[usize]) -> usize {
    if list.is_empty() {
        return 0;
    }
    pad(v);
    let off = v.len();
    put(v, list.len());
    for &x in list {
        u16le(v, x)
    }
    off
}
fn code_item(v: &mut Vec<u8>, ins: usize, code: &[u16]) -> usize {
    pad(v);
    let off = v.len();
    for x in [8, ins, 3, 0] {
        u16le(v, x)
    }
    put(v, 0);
    put(v, code.len());
    for &x in code {
        u16le(v, x as usize)
    }
    off
}
// 35c call format, up to three register arguments in this subset.
fn call(v: &mut Vec<u16>, op: u16, id: u16, regs: &[u16]) {
    let mut r = 0;
    for (i, x) in regs.iter().enumerate() {
        r |= x << (4 * i)
    }
    v.extend([op | ((regs.len() as u16) << 12), id, r]);
}
fn constant(v: &mut Vec<u16>, r: u16, x: u32) {
    v.extend([0x14 | (r << 8), x as u16, (x >> 16) as u16])
}
pub fn build(s: &Model) -> Vec<u8> {
    let class = format!("L{}/MainActivity;", s.package.replace('.', "/"));
    let me = class.as_str();
    let mut types = vec![
        "I", "F", "V", "Z", ACT, CTX, VIEW, GROUP, CLICK, COL, TEXT, BUTTON, SEQ, STR, BUNDLE,
        SCROLL, me,
    ];
    types.sort();
    let mut protos = vec![
        ("V", vec![]),
        ("V", vec![CTX]),
        ("V", vec![VIEW]),
        ("V", vec![BUNDLE]),
        ("V", vec!["I"]),
        ("V", vec!["F"]),
        ("V", vec![SEQ]),
        ("V", vec![CLICK]),
        (STR, vec!["I"]),
        ("I", vec![]),
    ];
    let mut methods = vec![
        (me, "<init>", "V", vec![]),
        (me, "onCreate", "V", vec![BUNDLE]),
        (me, "onClick", "V", vec![VIEW]),
        (ACT, "<init>", "V", vec![]),
        (ACT, "onCreate", "V", vec![BUNDLE]),
        (ACT, "setContentView", "V", vec![VIEW]),
        (COL, "<init>", "V", vec![CTX]),
        (SCROLL, "<init>", "V", vec![CTX]),
        (TEXT, "<init>", "V", vec![CTX]),
        (BUTTON, "<init>", "V", vec![CTX]),
        (COL, "setOrientation", "V", vec!["I"]),
        (COL, "setGravity", "V", vec!["I"]),
        (GROUP, "addView", "V", vec![VIEW]),
        (TEXT, "setText", "V", vec![SEQ]),
        (TEXT, "setTextSize", "V", vec!["F"]),
        (TEXT, "setTextColor", "V", vec!["I"]),
        (TEXT, "setGravity", "V", vec!["I"]),
        (VIEW, "setBackgroundColor", "V", vec!["I"]),
        (VIEW, "setOnClickListener", "V", vec![CLICK]),
        (VIEW, "setId", "V", vec!["I"]),
        (VIEW, "getId", "I", vec![]),
        (STR, "valueOf", STR, vec!["I"]),
        (SCROLL, "setFillViewport", "V", vec!["Z"]),
    ];
    // Boolean parameter is distinct from int in a method signature.
    let ty = |x| index(&types, x);
    protos.push(("V", vec!["Z"]));
    protos.sort();
    let short: Vec<String> = protos
        .iter()
        .map(|(r, p)| {
            std::iter::once(r)
                .chain(p)
                .map(|x| x.chars().next().unwrap())
                .collect()
        })
        .collect();
    methods.sort();
    let method = |c, n| methods.iter().position(|m| m.0 == c && m.1 == n).unwrap() as u16;
    let mut strings = types.clone();
    strings.extend(["count", "display"]);
    strings.extend(short.iter().map(String::as_str));
    for m in &methods {
        strings.push(m.1)
    }
    for node in &s.root.children {
        let w = &node.widget;
        if let Widget::Text(t, ..) | Widget::Button(t, _) = w {
            strings.push(t)
        }
    }
    strings.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    strings.dedup();
    let st = |x: &str| strings.iter().position(|s| *s == x).unwrap();
    let mut v = vec![0u8; 112];
    v[..8].copy_from_slice(b"dex\n035\0");
    patch(&mut v, 36, 112);
    patch(&mut v, 40, 0x12345678);
    let mut map = vec![(0, 1, 0)];
    for (i, (len, size)) in [
        (strings.len(), 4),
        (types.len(), 4),
        (protos.len(), 12),
        (2, 8),
        (methods.len(), 8),
        (1, 32),
    ]
    .into_iter()
    .enumerate()
    {
        let off = v.len();
        map.push((i + 1, len, off));
        patch(&mut v, 56 + i * 8, len);
        patch(&mut v, 60 + i * 8, off);
        v.resize(off + len * size, 0)
    }
    let data = v.len();
    patch(&mut v, 108, data);
    for (i, t) in types.iter().enumerate() {
        patch(&mut v, map[2].2 + 4 * i, st(t))
    }
    let mut lists = std::collections::BTreeMap::new();
    for p in protos.iter().map(|p| p.1.clone()).chain([vec![CLICK]]) {
        if !p.is_empty() && !lists.contains_key(&p) {
            let ids = p.iter().map(|x| ty(x)).collect::<Vec<_>>();
            lists.insert(p, write_list(&mut v, &ids));
        }
    }
    map.push((0x1001, lists.len(), data));
    for (i, (r, p)) in protos.iter().enumerate() {
        let off = map[3].2 + 12 * i;
        patch(&mut v, off, st(&short[i]));
        patch(&mut v, off + 4, ty(r));
        patch(&mut v, off + 8, *lists.get(p).unwrap_or(&0))
    }
    for (i, (t, name)) in [("I", "count"), (TEXT, "display")].into_iter().enumerate() {
        let off = map[4].2 + 8 * i;
        patch(&mut v, off, ty(me) | (ty(t) << 16));
        patch(&mut v, off + 4, st(name))
    }
    for (i, (c, n, r, p)) in methods.iter().enumerate() {
        let off = map[5].2 + 8 * i;
        patch(&mut v, off, ty(c) | (index(&protos, (*r, p.clone())) << 16));
        patch(&mut v, off + 4, st(n))
    }
    map.push((0x2002, strings.len(), v.len()));
    for (i, t) in strings.iter().enumerate() {
        let off = v.len();
        patch(&mut v, map[1].2 + 4 * i, off);
        mutf(&mut v, t)
    }
    // onCreate: v6 = this, v7 = Bundle, v0 = column, v4 = scroll view.
    let mut init = vec![];
    call(&mut init, 0x70, method(ACT, "<init>"), &[7]);
    init.push(14);
    let mut create = vec![];
    let b = &mut create;
    call(b, 0x6f, method(ACT, "onCreate"), &[6, 7]);
    let invoke = |b: &mut Vec<u16>, c, n, r: &[u16]| call(b, 0x6e, method(c, n), r);
    let make = |b: &mut Vec<u16>, r: u16, c| {
        b.extend([0x22 | (r << 8), ty(c) as u16]);
        call(b, 0x70, method(c, "<init>"), &[r, 6])
    };
    make(b, 4, SCROLL);
    make(b, 0, COL);
    constant(b, 2, 1);
    invoke(b, SCROLL, "setFillViewport", &[4, 2]);
    invoke(b, COL, "setOrientation", &[0, 2]);
    constant(b, 2, 17);
    invoke(b, COL, "setGravity", &[0, 2]);
    constant(b, 2, s.root.bg | 0xff000000);
    invoke(b, VIEW, "setBackgroundColor", &[4, 2]);
    constant(b, 3, s.start() as u32);
    b.extend([0x6359, 0]); // iput count
    let render = |b: &mut Vec<u16>| {
        call(b, 0x71, method(STR, "valueOf"), &[3]);
        b.push(0x020c);
        invoke(b, TEXT, "setText", &[1, 2])
    };
    for node in &s.root.children {
        let w = &node.widget;
        let is_button = matches!(w, Widget::Button(..));
        make(b, 1, if is_button { BUTTON } else { TEXT });
        if let Widget::Text(t, ..) | Widget::Button(t, _) = w {
            b.extend([0x021a, st(t) as u16]);
            invoke(b, TEXT, "setText", &[1, 2])
        }
        if let Widget::Button(_, id) = w {
            constant(b, 2, id.event() as u32);
            invoke(b, VIEW, "setId", &[1, 2]);
            invoke(b, VIEW, "setOnClickListener", &[1, 6])
        } else {
            let (size, color) = match w {
                Widget::Text(_, size, color) => (*size, *color),
                _ => {
                    b.extend([0x615b, 1]);
                    render(b);
                    (56, 0x72e1cc)
                }
            };
            constant(b, 2, (size as f32).to_bits());
            invoke(b, TEXT, "setTextSize", &[1, 2]);
            constant(b, 2, color | 0xff000000);
            invoke(b, TEXT, "setTextColor", &[1, 2]);
            constant(b, 2, 17);
            invoke(b, TEXT, "setGravity", &[1, 2]);
        }
        invoke(b, GROUP, "addView", &[0, 1]);
    }
    invoke(b, GROUP, "addView", &[4, 0]);
    invoke(b, ACT, "setContentView", &[6, 4]);
    b.push(14);
    // onClick: use view IDs as event tags. Each branch ends in return-void.
    let mut click = vec![];
    let b = &mut click;
    invoke(b, VIEW, "getId", &[7]);
    b.push(0x000a);
    for (i, binding) in s.actions.iter().enumerate() {
        constant(b, 2, (i + 1) as u32);
        let branch = b.len();
        b.extend([0x2033, 0]);
        match binding.action {
            Action::Add(k) => {
                b.extend([0x6352, 0]);
                constant(b, 2, k as u32);
                b.push(0x23b0)
            }
            Action::Reset => constant(b, 3, s.initial(binding.target) as u32),
        }
        b.extend([0x6359, 0, 0x6154, 1]);
        render(b);
        b.push(14);
        b[branch + 1] = (b.len() - branch) as u16;
    }
    b.push(14);
    let ctor = code_item(&mut v, 1, &init);
    let onclick = code_item(&mut v, 2, &click);
    let oncreate = code_item(&mut v, 2, &create);
    map.push((0x2001, 3, ctor));
    let classdata = v.len();
    map.push((0x2000, 1, classdata));
    // counts, private fields, direct constructor and sorted virtual methods
    for x in [
        0,
        2,
        1,
        2,
        0,
        2,
        1,
        2,
        method(me, "<init>") as usize,
        0x10001,
        ctor,
        method(me, "onClick") as usize,
        1,
        onclick,
        (method(me, "onCreate") - method(me, "onClick")) as usize,
        4,
        oncreate,
    ] {
        leb(&mut v, x)
    }
    for (i, x) in [
        ty(me),
        1,
        ty(ACT),
        lists[&vec![CLICK]],
        0xffffffff,
        0,
        classdata,
        0,
    ]
    .into_iter()
    .enumerate()
    {
        patch(&mut v, map[6].2 + 4 * i, x)
    }
    pad(&mut v);
    let mo = v.len();
    patch(&mut v, 52, mo);
    map.push((0x1000, 1, mo));
    put(&mut v, map.len());
    for (kind, n, off) in map {
        put(&mut v, kind);
        put(&mut v, n);
        put(&mut v, off)
    }
    let len = v.len();
    patch(&mut v, 32, len);
    patch(&mut v, 104, len - data);
    let digest = hash::sha1(&v[32..]);
    v[12..32].copy_from_slice(&digest);
    let sum = hash::adler(&v[12..]);
    patch(&mut v, 8, sum as usize);
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supplementary() {
        let mut v = vec![];
        mutf(&mut v, "😀");
        assert_eq!(v, [2, 237, 160, 189, 237, 184, 128, 0])
    }
    #[test]
    fn header() {
        let v = build(&crate::sample());
        assert_eq!(
            v.len(),
            u32::from_le_bytes(v[32..36].try_into().unwrap()) as usize
        );
        assert_eq!(&v[12..32], hash::sha1(&v[32..]))
    }
}

// Exercise the generated click instructions, independently of Action::apply.
// Only the integer and branch subset is interpreted. Android calls are mocked.
#[cfg(test)]
mod click_tests {
    use super::*;
    fn simulate(dex: &[u8], id: i32, mut count: i32) -> i32 {
        let word = |i: usize| u32::from_le_bytes(dex[i..i + 4].try_into().unwrap()) as usize;
        let map = word(52);
        let rec = (0..word(map))
            .map(|n| map + 4 + n * 12)
            .find(|&i| word(i) == 0x2001)
            .unwrap();
        let ctor = word(rec + 8);
        let click = (ctor + 16 + 2 * word(ctor + 12) + 3) & !3;
        let code: Vec<_> = dex[click + 16..click + 16 + word(click + 12) * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|s| u16::from_le_bytes(*s))
            .collect();
        let mut pc = 0;
        let mut r = [0i32; 8];
        for _ in 0..500 {
            let op = code[pc];
            let a = ((op >> 8) & 15) as usize;
            let b = (op >> 12) as usize;
            pc += match op & 255 {
                0x6e | 0x71 => 3,
                0x0a => {
                    r[a] = id;
                    1
                }
                0x0c => 1,
                0x14 => {
                    r[a] = (code[pc + 1] as i32) | ((code[pc + 2] as i32) << 16);
                    3
                }
                0x33 => {
                    if r[a] != r[b] {
                        code[pc + 1] as usize
                    } else {
                        2
                    }
                }
                0x52 => {
                    r[a] = count;
                    2
                }
                0x54 => 2,
                0x59 => {
                    count = r[a];
                    2
                }
                0xb0 => {
                    r[a] = r[a].wrapping_add(r[b]);
                    1
                }
                0x0e => return count,
                _ => panic!("unrecognized instruction"),
            }
        }
        panic!("no return")
    }
    #[test]
    fn click_bytecode() {
        let s = crate::Screen::new("dev.test.demo", "Focus")
            .counter(17)
            .button("A", Action::Add(40000))
            .button("B", Action::Add(-5))
            .button("C", Action::Reset);
        let d = build(&crate::App::new(s).validate().unwrap());
        assert_eq!(simulate(&d, 1, 7), 40007);
        assert_eq!(simulate(&d, 2, 2), -3);
        assert_eq!(simulate(&d, 3, 5), 17);
        assert_eq!(simulate(&d, 4, 5), 5)
    }
}

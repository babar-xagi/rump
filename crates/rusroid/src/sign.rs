// Temporary, disposable test identities ONLY. Variable-time arithmetic, no key
// storage or secret wiping. Never use this code with a production signing key.
use crate::hash::sha;
use std::{
    fs::File,
    io::{self, Read},
};
// Little-endian base-2^32 limbs. Operands in modular operations have equal width.
type Num = Vec<u32>;
fn bytes(n: &[u32]) -> Vec<u8> {
    n.iter().rev().flat_map(|x| x.to_be_bytes()).collect()
}
fn number(b: &[u8]) -> Num {
    b.rchunks_exact(4)
        .map(|c| u32::from_be_bytes(c.try_into().unwrap()))
        .collect()
}
fn sub(x: &mut [u32], y: &[u32]) {
    let mut borrow = 0i64;
    for (a, b) in x.iter_mut().zip(y) {
        let t = *a as i64 - *b as i64 + borrow;
        *a = t as u32;
        borrow = t >> 32
    }
}
fn smaller(a: &[u32], b: &[u32]) -> bool {
    a.iter().rev().cmp(b.iter().rev()).is_lt()
}
fn small(n: usize, x: u32) -> Num {
    let mut v = vec![0; n];
    v[0] = x;
    v
}
fn addmul(t: &mut [u32], a: &[u32], b: u32) {
    let mut carry = 0u64;
    for (i, &x) in a.iter().enumerate() {
        let z = x as u64 * b as u64 + t[i] as u64 + carry;
        t[i] = z as u32;
        carry = z >> 32
    }
    let mut j = a.len();
    while carry != 0 {
        let z = t[j] as u64 + carry;
        t[j] = z as u32;
        carry = z >> 32;
        j += 1
    }
}
fn product(a: &[u32], b: &[u32]) -> Num {
    let mut v = vec![0; a.len() + b.len()];
    for (i, &x) in b.iter().enumerate() {
        addmul(&mut v[i..], a, x)
    }
    v
}
fn rem(a: &[u32], m: u64) -> u64 {
    a.iter().rev().fold(0, |r, x| ((r << 32) + *x as u64) % m)
}
struct Mod<'a> {
    n: &'a [u32],
    inv: u32,
    one: Num,
    rr: Num,
}
impl<'a> Mod<'a> {
    fn new(n: &'a [u32]) -> Self {
        let mut inv = 1u32;
        for _ in 0..5 {
            inv = inv.wrapping_mul(2u32.wrapping_sub(n[0].wrapping_mul(inv)))
        }
        let double = |x: &mut Num| {
            for _ in 0..32 * n.len() {
                let mut c = 0;
                for a in x.iter_mut() {
                    let hi = *a >> 31;
                    *a = (*a << 1) | c;
                    c = hi
                }
                if c != 0 || !smaller(x, n) {
                    sub(x, n)
                }
            }
        };
        let mut one = small(n.len(), 1);
        double(&mut one);
        let mut rr = one.clone();
        double(&mut rr);
        Self {
            n,
            inv: inv.wrapping_neg(),
            one,
            rr,
        }
    }
    // Montgomery reduction, one limb at a time.
    fn mul(&self, a: &[u32], b: &[u32]) -> Num {
        let k = self.n.len();
        let mut t = vec![0; k * 2 + 2];
        for (i, &x) in b.iter().enumerate() {
            addmul(&mut t[i..], a, x);
            let factor = t[i].wrapping_mul(self.inv);
            addmul(&mut t[i..], self.n, factor)
        }
        let mut out = t[k..2 * k].to_vec();
        if t[2 * k] != 0 || !smaller(&out, self.n) {
            sub(&mut out, self.n)
        }
        out
    }
    fn power(&self, base: &[u32], exp: &[u32]) -> Num {
        let x = self.mul(base, &self.rr);
        let mut y = self.one.clone();
        for &e in exp.iter().rev() {
            for b in (0..32).rev() {
                y = self.mul(&y, &y);
                if (e >> b) & 1 == 1 {
                    y = self.mul(&y, &x)
                }
            }
        }
        y
    }
    fn normal(&self, x: &[u32]) -> Num {
        self.mul(x, &small(self.n.len(), 1))
    }
}
fn prime(rng: &mut impl Read) -> io::Result<Num> {
    let mut buf = [0; 128];
    // 3 mod 4 simplifies Miller-Rabin to a single odd exponent.
    'candidate: loop {
        rng.read_exact(&mut buf)?;
        buf[0] |= 192;
        buf[127] |= 3;
        let p = number(&buf);
        if rem(&p, 65537) == 1 || (3..2000).step_by(2).any(|d| rem(&p, d) == 0) {
            continue;
        }
        let mut exp = p.clone();
        let mut carry = 0;
        for x in exp.iter_mut().rev() {
            let bit = *x << 31;
            *x = (*x >> 1) | carry;
            carry = bit
        }
        let m = Mod::new(&p);
        let mut minus = p.clone();
        sub(&mut minus, &m.one);
        for _ in 0..40 {
            let a = loop {
                rng.read_exact(&mut buf)?;
                let a = number(&buf);
                if smaller(&a, &p) && smaller(&small(32, 1), &a) {
                    break a;
                }
            };
            let x = m.power(&a, &exp);
            if x != m.one && x != minus {
                continue 'candidate;
            }
        }
        return Ok(p);
    }
}
pub struct Demo {
    modulus: Num,
    exponent: Num,
}
impl Demo {
    pub fn generate() -> io::Result<Self> {
        let rng = File::open("/dev/urandom").map_err(|_| {
            io::Error::other(
                "Demo signing requires /dev/urandom. Run in Linux or WSL2, or use unsigned.",
            )
        })?;
        Self::from_entropy(rng)
    }
    fn from_entropy(mut rng: impl Read) -> io::Result<Self> {
        let mut p = prime(&mut rng)?;
        let mut q = prime(&mut rng)?;
        if p == q {
            return Err(io::Error::other("Repeated random prime"));
        }
        let modulus = product(&p, &q);
        p[0] -= 1;
        q[0] -= 1;
        let phi = product(&p, &q);
        let r = rem(&phi, 65537);
        let k = (1..65537u64)
            .find(|x| (r * x + 1).is_multiple_of(65537))
            .unwrap();
        let mut d = small(65, 1);
        addmul(&mut d, &phi, k as u32);
        let mut carry = 0;
        for x in d.iter_mut().rev() {
            let t = (carry << 32) + *x as u64;
            *x = (t / 65537) as u32;
            carry = t % 65537
        }
        assert_eq!(carry, 0);
        assert_eq!(d.pop(), Some(0));
        Ok(Self {
            modulus,
            exponent: d,
        })
    }
    pub fn signature(&self, data: &[u8]) -> Vec<u8> {
        // EMSA-PKCS1-v1_5 with SHA-256
        let mut msg = vec![0, 1];
        msg.resize(204, 255);
        msg.push(0);
        msg.extend([
            0x30, 0x31, 0x30, 0x0d, 6, 9, 0x60, 0x86, 0x48, 1, 0x65, 3, 4, 2, 1, 5, 0, 4, 32,
        ]);
        msg.extend(sha(data));
        let m = Mod::new(&self.modulus);
        let x = number(&msg);
        let s = m.normal(&m.power(&x, &self.exponent));
        assert_eq!(m.normal(&m.power(&s, &[65537])), x);
        bytes(&s)
    }
    pub fn identity(&self) -> (Vec<u8>, Vec<u8>) {
        let alg = |id| seq(&[der(6, &[42, 134, 72, 134, 247, 13, 1, 1, id]), der(5, &[])]);
        let cn = seq(&[der(
            49,
            &seq(&[der(6, &[85, 4, 3]), der(12, b"Rusroid Temporary Demo")]),
        )]);
        let dates = seq(&[der(23, b"240101000000Z"), der(23, b"491231235959Z")]);
        let bits = |v: Vec<u8>| der(3, &[vec![0], v].concat());
        let rsa = seq(&[
            der(2, &[vec![0], bytes(&self.modulus)].concat()),
            der(2, &[1, 0, 1]),
        ]);
        let spki = seq(&[alg(1), bits(rsa)]);
        let tbs = seq(&[der(2, &[1]), alg(11), cn.clone(), dates, cn, spki.clone()]);
        let sig = self.signature(&tbs);
        (seq(&[tbs, alg(11), bits(sig)]), spki)
    }
}
fn der(tag: u8, b: &[u8]) -> Vec<u8> {
    let n = b.len();
    let mut out = vec![tag];
    if n < 128 {
        out.push(n as u8)
    } else if n < 256 {
        out.extend([129, n as u8])
    } else {
        out.push(130);
        out.extend((n as u16).to_be_bytes())
    }
    out.extend(b);
    out
}
fn seq(parts: &[Vec<u8>]) -> Vec<u8> {
    der(48, &parts.concat())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_entropy() {
        assert!(
            matches!(Demo::from_entropy(io::empty()), Err(e) if e.kind() == io::ErrorKind::UnexpectedEof)
        );
    }
    #[test]
    fn modular() {
        for n in [17u32, 257, 65537, 4294967291] {
            let a = [n];
            let m = Mod::new(&a);
            for x in [2, 7, n - 1] {
                assert_eq!(
                    m.normal(&m.power(&[x], &[2])),
                    [(x as u64 * x as u64 % n as u64) as u32]
                )
            }
        }
    }
    #[test]
    fn long_product() {
        assert_eq!(
            product(&[u32::MAX; 2], &[u32::MAX; 2]),
            [1, 0, u32::MAX - 1, u32::MAX]
        )
    }
}

//! Fixed-width unsigned integers for edge weights. A weight is a stack of
//! priority fields, one per pairing criterion, and arithmetic wraps.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W<const N: usize>(pub [u64; N]);

impl<const N: usize> W<N> {
    pub const ZERO: Self = W([0; N]);

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.0.iter().all(|&l| l == 0)
    }

    #[inline]
    pub fn add(&self, o: &Self) -> Self {
        let mut r = [0; N];
        let mut carry = false;
        for i in 0..N {
            let (a, c1) = self.0[i].overflowing_add(o.0[i]);
            let (b, c2) = a.overflowing_add(carry as u64);
            r[i] = b;
            carry = c1 | c2;
        }
        W(r)
    }

    #[inline]
    pub fn sub(&self, o: &Self) -> Self {
        let mut r = [0; N];
        let mut borrow = false;
        for i in 0..N {
            let (a, b1) = self.0[i].overflowing_sub(o.0[i]);
            let (b, b2) = a.overflowing_sub(borrow as u64);
            r[i] = b;
            borrow = b1 | b2;
        }
        W(r)
    }

    #[inline]
    pub fn small(v: u64) -> Self {
        let mut r = [0; N];
        r[0] = v;
        W(r)
    }

    #[inline]
    pub fn add_small(&self, v: u64) -> Self {
        self.add(&Self::small(v))
    }

    #[inline]
    pub fn sub_small(&self, v: u64) -> Self {
        self.sub(&Self::small(v))
    }

    #[inline]
    pub fn or_small(&mut self, v: u64) {
        self.0[0] |= v;
    }

    #[inline]
    pub fn set_bit(&mut self, bit: u32) {
        self.0[(bit / 64) as usize] |= 1 << (bit % 64);
    }

    pub fn shl(&self, bits: u32) -> Self {
        let (limbs, shift) = ((bits / 64) as usize, bits % 64);
        let mut r = [0; N];
        for i in (limbs..N).rev() {
            r[i] = self.0[i - limbs] << shift;
            if shift > 0 && i > limbs {
                r[i] |= self.0[i - limbs - 1] >> (64 - shift);
            }
        }
        W(r)
    }

    pub fn half(&self) -> Self {
        let mut r = [0; N];
        for i in 0..N {
            r[i] = self.0[i] >> 1;
            if i + 1 < N {
                r[i] |= self.0[i + 1] << 63;
            }
        }
        W(r)
    }

    /// The value with the low `bits` bits set.
    pub fn ones(bits: u32) -> Self {
        let mut r = [0; N];
        for (i, limb) in r.iter_mut().enumerate() {
            let low = 64 * i as u32;
            if bits >= low + 64 {
                *limb = u64::MAX;
            } else if bits > low {
                *limb = (1 << (bits - low)) - 1;
            }
        }
        W(r)
    }
}

impl<const N: usize> Ord for W<N> {
    #[inline]
    fn cmp(&self, o: &Self) -> Ordering {
        for i in (0..N).rev() {
            match self.0[i].cmp(&o.0[i]) {
                Ordering::Equal => {}
                other => return other,
            }
        }
        Ordering::Equal
    }
}

impl<const N: usize> PartialOrd for W<N> {
    #[inline]
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

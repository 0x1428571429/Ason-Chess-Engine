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

/// A weight in eight bytes: its low bits, and the place of the others in a
/// `Table`. Within one table, equal weights are equal here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packed(u64);

/// Bits kept in place. The ordering rules, which tell apart pairs of otherwise
/// equal players, change only these.
const LOW: u32 = 40;

impl Packed {
    pub const ZERO: Self = Packed(0);
}

/// The distinct high parts of the weights of one matching problem.
pub struct Table<const N: usize> {
    /// With the low bits zero. The first one is zero.
    highs: Vec<W<N>>,
    /// Open addressing over `highs`: a place plus one, or zero. The length is a
    /// power of two.
    slots: Vec<u32>,
    last: usize,
}

impl<const N: usize> Table<N> {
    pub fn new() -> Self {
        let mut table = Table { highs: Vec::new(), slots: vec![0; 64], last: 0 };
        table.place(&W::ZERO);
        table
    }

    #[inline]
    pub fn unpack(&self, packed: Packed) -> W<N> {
        let mut w = self.highs[(packed.0 >> LOW) as usize];
        w.0[0] |= packed.0 & ((1 << LOW) - 1);
        w
    }

    pub fn pack(&mut self, w: &W<N>) -> Packed {
        let low = w.0[0] & ((1 << LOW) - 1);
        let mut high = *w;
        high.0[0] ^= low;
        if self.highs[self.last] != high {
            self.last = self.place(&high);
        }
        Packed((self.last as u64) << LOW | low)
    }

    fn slot(&self, high: &W<N>) -> usize {
        let mixed = high.0.iter().fold(0u64, |h, l| (h.rotate_left(23) ^ l).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mask = self.slots.len() - 1;
        let mut slot = (mixed >> 32) as usize & mask;
        while self.slots[slot] != 0 && self.highs[self.slots[slot] as usize - 1] != *high {
            slot = (slot + 1) & mask;
        }
        slot
    }

    fn place(&mut self, high: &W<N>) -> usize {
        let slot = self.slot(high);
        if self.slots[slot] != 0 {
            return self.slots[slot] as usize - 1;
        }
        let place = self.highs.len();
        assert!(place < 1 << (64 - LOW), "too many distinct weights");
        self.highs.push(*high);
        self.slots[slot] = place as u32 + 1;
        if self.highs.len() * 2 > self.slots.len() {
            self.slots = vec![0; self.slots.len() * 2];
            for i in 0..self.highs.len() {
                let slot = self.slot(&self.highs[i]);
                self.slots[slot] = i as u32 + 1;
            }
        }
        place
    }
}

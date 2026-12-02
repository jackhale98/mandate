//! Deterministic math (DEC-041 rule 4). All transcendental functions go through
//! `libm` so native and WASM builds produce bit-identical results.
//! `sqrt` and basic arithmetic are IEEE-754 correctly rounded on all targets.
//! `max`, `min` and the total order go through [`PortableFloat`]: the std
//! forms leave a zero's sign or a NaN's sign to the platform.

use core::cmp::Ordering;

#[inline]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
#[inline]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
#[inline]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
#[inline]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
#[inline]
pub fn tanh(x: f64) -> f64 {
    libm::tanh(x)
}
#[inline]
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
#[inline]
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}
#[inline]
pub fn floor(x: f64) -> f64 {
    libm::floor(x)
}

/// `x` to an integer power, by squaring and multiplying in a fixed order.
/// `f64::powi` leaves its rounding unspecified ("may differ between
/// platforms or Rust versions"; LLVM may fold it with the build machine's
/// `pow`), so the engine uses this. The order is that of the runtime routine
/// `powi` calls today (`__powidf2`), so results are those of before.
#[inline]
pub fn powi(x: f64, n: i32) -> f64 {
    let mut base = x;
    let mut e = n.unsigned_abs();
    let mut acc = 1.0;
    loop {
        if e & 1 != 0 {
            acc *= base;
        }
        e >>= 1;
        if e == 0 {
            break;
        }
        base *= base;
    }
    if n < 0 { 1.0 / acc } else { acc }
}

/// Round half away from zero (portable; avoids `f64::round` semantics drift).
#[inline]
pub fn round_half_away(x: f64) -> f64 {
    if x >= 0.0 {
        libm::floor(x + 0.5)
    } else {
        -libm::floor(-x + 0.5)
    }
}

/// Logistic sigmoid.
#[inline]
pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + exp(-x))
}

/// Clamp to `[0, 1]`, mapping NaN to 0 (NaN guard at system boundaries).
#[inline]
pub fn clamp01(x: f64) -> f64 {
    if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) }
}

/// Clamp to `[lo, hi]`, mapping NaN to `lo`.
#[inline]
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x.is_nan() { lo } else { x.clamp(lo, hi) }
}

#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Float `max`, `min` and ordering with every result defined (DEC-041).
///
/// `f64::max`/`min` (and the `f32` forms) may return either zero when given
/// `+0.0` and `-0.0`, and the choice differs between targets and between
/// constant folding and run time. `total_cmp` orders NaNs by their sign bit,
/// which hardware sets differently (x86 makes negative NaNs, ARM positive).
/// The engine uses these instead; clippy disallows the std forms.
pub trait PortableFloat: Copy {
    /// The larger, with `-0.0 < +0.0`; a NaN loses to a number (as
    /// `f64::max`), and two NaNs give the canonical NaN.
    fn pmax(self, other: Self) -> Self;
    /// The smaller, with `-0.0 < +0.0`; a NaN loses to a number (as
    /// `f64::min`), and two NaNs give the canonical NaN.
    fn pmin(self, other: Self) -> Self;
    /// `total_cmp` with every NaN taken as the canonical positive quiet NaN:
    /// numbers order as `total_cmp` orders them (`-0.0` before `+0.0`), and
    /// every NaN is equal to every other and after `+inf`, whatever its sign
    /// or payload. Same signature as `total_cmp`, so `sort_by(f64::pcmp)`.
    fn pcmp(&self, other: &Self) -> Ordering;
}

macro_rules! portable_float {
    ($t:ty, $nan_bits:expr) => {
        impl PortableFloat for $t {
            #[inline]
            fn pmax(self, other: $t) -> $t {
                if self > other {
                    self
                } else if other > self {
                    other
                } else if self == other {
                    // Equal: only two zeros can differ, and +0 is the larger.
                    if self.is_sign_negative() { other } else { self }
                } else if self.is_nan() {
                    if other.is_nan() {
                        <$t>::from_bits($nan_bits)
                    } else {
                        other
                    }
                } else {
                    self
                }
            }

            #[inline]
            fn pmin(self, other: $t) -> $t {
                if self < other {
                    self
                } else if other < self {
                    other
                } else if self == other {
                    // Equal: only two zeros can differ, and -0 is the smaller.
                    if self.is_sign_negative() { self } else { other }
                } else if self.is_nan() {
                    if other.is_nan() {
                        <$t>::from_bits($nan_bits)
                    } else {
                        other
                    }
                } else {
                    self
                }
            }

            #[inline]
            #[allow(clippy::disallowed_methods)]
            fn pcmp(&self, other: &$t) -> Ordering {
                let canon = |x: $t| {
                    if x.is_nan() {
                        <$t>::from_bits($nan_bits)
                    } else {
                        x
                    }
                };
                canon(*self).total_cmp(&canon(*other))
            }
        }
    };
}

portable_float!(f64, 0x7ff8_0000_0000_0000_u64);
portable_float!(f32, 0x7fc0_0000_u32);

/// Numerically stable softmax over utilities, written into `out`.
pub fn softmax(utilities: &[f64], out: &mut Vec<f64>) {
    out.clear();
    if utilities.is_empty() {
        return;
    }
    let max = utilities.iter().copied().fold(f64::NEG_INFINITY, f64::pmax);
    let mut sum = 0.0;
    for &u in utilities {
        let e = exp(u - max);
        out.push(e);
        sum += e;
    }
    if sum > 0.0 {
        for v in out.iter_mut() {
            *v /= sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEG_NAN: f64 = f64::from_bits(0xfff8_0000_0000_0000);
    const PAYLOAD_NAN: f64 = f64::from_bits(0x7ff0_0000_0000_0001);

    fn bits(x: f64) -> u64 {
        x.to_bits()
    }

    #[test]
    fn pmax_pmin_give_a_defined_zero() {
        let (p, n) = (0.0_f64, -0.0_f64);
        assert_eq!(bits(p.pmax(n)), bits(p));
        assert_eq!(bits(n.pmax(p)), bits(p));
        assert_eq!(bits(n.pmax(n)), bits(n));
        assert_eq!(bits(p.pmin(n)), bits(n));
        assert_eq!(bits(n.pmin(p)), bits(n));
        assert_eq!(bits(p.pmin(p)), bits(p));
        let (pf, nf) = (0.0_f32, -0.0_f32);
        assert_eq!(pf.pmax(nf).to_bits(), pf.to_bits());
        assert_eq!(nf.pmax(pf).to_bits(), pf.to_bits());
        assert_eq!(pf.pmin(nf).to_bits(), nf.to_bits());
        assert_eq!(nf.pmin(pf).to_bits(), nf.to_bits());
        // Through black_box too, so constant folding is not what is tested.
        use std::hint::black_box;
        assert_eq!(bits(black_box(n).pmax(black_box(p))), bits(p));
        assert_eq!(bits(black_box(p).pmin(black_box(n))), bits(n));
    }

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn pmax_pmin_agree_with_std_away_from_zeros_and_nans() {
        let xs = [
            -1e300,
            -2.5,
            -1.0,
            -1e-310,
            1e-310,
            0.5,
            1.0,
            3.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        for &a in &xs {
            for &b in &xs {
                assert_eq!(bits(a.pmax(b)), bits(a.max(b)), "{a} {b}");
                assert_eq!(bits(a.pmin(b)), bits(a.min(b)), "{a} {b}");
                let (af, bf) = (a as f32, b as f32);
                if af == 0.0 || bf == 0.0 {
                    continue; // the subnormal f64s round to f32 zeros
                }
                assert_eq!(af.pmax(bf).to_bits(), af.max(bf).to_bits(), "{a} {b}");
                assert_eq!(af.pmin(bf).to_bits(), af.min(bf).to_bits(), "{a} {b}");
            }
        }
    }

    /// std `clamp` stays allowed: it is documented as "max if self is
    /// greater than max, min if less than min, otherwise self", comparisons
    /// only, so a zero keeps its sign on every target.
    #[test]
    fn std_clamp_keeps_the_zero_it_is_given() {
        use std::hint::black_box;
        assert_eq!(
            black_box(-0.0_f64).clamp(0.0, 1.0).to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(
            black_box(0.0_f64).clamp(-1.0, -0.0).to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            black_box(-0.0_f32).clamp(0.0, 1.0).to_bits(),
            (-0.0_f32).to_bits()
        );
    }

    #[test]
    fn pmax_pmin_pass_over_nans() {
        for nan in [f64::NAN, NEG_NAN, PAYLOAD_NAN] {
            assert_eq!(nan.pmax(2.0), 2.0);
            assert_eq!(2.0_f64.pmax(nan), 2.0);
            assert_eq!(nan.pmin(-0.0).to_bits(), (-0.0_f64).to_bits());
            assert_eq!((-0.0_f64).pmin(nan).to_bits(), (-0.0_f64).to_bits());
            for other in [f64::NAN, NEG_NAN, PAYLOAD_NAN] {
                assert_eq!(nan.pmax(other).to_bits(), 0x7ff8_0000_0000_0000);
                assert_eq!(nan.pmin(other).to_bits(), 0x7ff8_0000_0000_0000);
            }
        }
        let nf = f32::from_bits(0xffc0_0000);
        assert_eq!(nf.pmax(1.0), 1.0);
        assert_eq!(nf.pmin(nf).to_bits(), 0x7fc0_0000);
    }

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn pcmp_is_total_cmp_with_one_nan() {
        let xs = [
            f64::NEG_INFINITY,
            -3.0,
            -0.0,
            0.0,
            1e-310,
            2.0,
            f64::INFINITY,
        ];
        for &a in &xs {
            for &b in &xs {
                assert_eq!(a.pcmp(&b), a.total_cmp(&b), "{a} {b}");
            }
        }
        // total_cmp puts a negative NaN first and a positive one last; pcmp
        // puts every NaN last and equal to each other.
        assert_eq!(NEG_NAN.total_cmp(&-1.0), Ordering::Less);
        for nan in [f64::NAN, NEG_NAN, PAYLOAD_NAN] {
            assert_eq!(nan.pcmp(&f64::INFINITY), Ordering::Greater);
            assert_eq!(f64::NEG_INFINITY.pcmp(&nan), Ordering::Less);
            for other in [f64::NAN, NEG_NAN, PAYLOAD_NAN] {
                assert_eq!(nan.pcmp(&other), Ordering::Equal);
            }
        }
        let mut v = [1.0, NEG_NAN, -0.0, f64::NAN, 0.0, -2.0];
        v.sort_by(f64::pcmp);
        assert_eq!(
            &v[..4].iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            &[
                (-2.0_f64).to_bits(),
                (-0.0_f64).to_bits(),
                0,
                1.0_f64.to_bits()
            ]
        );
        assert!(v[4].is_nan() && v[5].is_nan());
        let nf = f32::from_bits(0xffc0_0000);
        assert_eq!(nf.pcmp(&f32::INFINITY), Ordering::Greater);
        assert_eq!(nf.pcmp(&f32::NAN), Ordering::Equal);
        assert_eq!((-0.0_f32).pcmp(&0.0), Ordering::Less);
    }

    #[test]
    fn softmax_sums_to_one() {
        let mut out = Vec::new();
        softmax(&[1.0, 2.0, 3.0, -50.0], &mut out);
        let s: f64 = out.iter().sum();
        assert!((s - 1.0).abs() < 1e-12);
        assert!(out[2] > out[1] && out[1] > out[0]);
    }

    #[test]
    fn rounding() {
        assert_eq!(round_half_away(2.5), 3.0);
        assert_eq!(round_half_away(-2.5), -3.0);
        assert_eq!(round_half_away(2.4999), 2.0);
        assert_eq!(clamp01(f64::NAN), 0.0);
    }

    /// The same bits as the runtime `powi` (exponent unknown at compile
    /// time), so moving the engine onto `powi` moved no outcome.
    #[test]
    #[allow(clippy::disallowed_methods)]
    fn powi_is_the_runtime_powi() {
        use std::hint::black_box;
        for &x in &[0.0, -0.0, 0.5, 0.85, 0.9, 1.1, -1.7, 3.0, 1e-3, 123.456] {
            assert_eq!(powi(x, 2).to_bits(), (x * x).to_bits());
            for n in -12..=40 {
                let want = black_box(x).powi(black_box(n));
                assert_eq!(powi(x, n).to_bits(), want.to_bits(), "{x}^{n}");
            }
        }
    }
}

//! The canonical number form — the `.NET Double.ToString("R", InvariantCulture)`
//! layout every Fuaran wire writes a number in. The twin of the reference
//! `formatFiniteDouble` (`Fuaran.Core.Wire`), so a number a Rust host writes is the
//! number every other host writes.

use crate::prelude::*;
use core::fmt::{self, Write};

/// The canonical number form: finite doubles in the canonical layout, the IEEE
/// specials as quoted sentinel strings, negative zero collapsed to `0`.
pub fn format_number(n: f64) -> String {
    if n.is_nan() {
        "\"NaN\"".to_string()
    } else if n == f64::INFINITY {
        "\"Infinity\"".to_string()
    } else if n == f64::NEG_INFINITY {
        "\"-Infinity\"".to_string()
    } else {
        format_finite_double(n)
    }
}

/// Renders a finite `f64` in the canonical Fuaran wire form, matching
/// `.NET Double.ToString("R", InvariantCulture)`:
///
/// - the shortest significant digits that round-trip, and of those the nearest to
///   `f`. That settles all but 2^53 finite doubles, which lie exactly halfway
///   between two such digit strings: there the string whose last digit is even is
///   the canonical one, as .NET, V8, CPython and Go write it, and Rust's own
///   formatting writes the upper one (DECISIONS.md D24);
/// - fixed-point layout iff the leading-digit exponent is in `[-4, 16]`;
/// - otherwise scientific with an uppercase `E`, an always-present exponent sign,
///   and a ≥2-digit zero-padded exponent;
/// - negative zero collapses to `"0"`.
///
/// `NaN` and `±Inf` are not representable on the wire and a caller refuses them
/// upstream; handed one anyway, this writes the reference's answer for it, the
/// bare round-trip token `NaN` / `Infinity` / `-Infinity` (`Double.ToString("R")`):
/// text no reader takes and the bytes of no string, never a panic (Phase 779,
/// DECISIONS.md D23). This mirrors the reference `formatFiniteDouble`; the shared
/// corpus's `metric-float-*` fixtures pin the divergence-zone values.
pub fn format_finite_double(f: f64) -> String {
    let mut out = String::new();
    write_finite_double(f, &mut out).expect("a String accepts every write");
    out
}

/// [`format_finite_double`] written through `out`, building nothing: the
/// shortest digits are rendered into a buffer on the stack and laid out from
/// there. The form the invocation's identity is written in, so a number in it
/// costs no allocation (DECISIONS.md D12).
pub(crate) fn write_finite_double<W: Write + ?Sized>(f: f64, out: &mut W) -> fmt::Result {
    if f == 0.0 {
        return out.write_str("0"); // collapses -0.0 to 0 (−0.0 == 0.0 in IEEE 754)
    }
    if f.is_nan() {
        return out.write_str("NaN");
    }
    if f.is_infinite() {
        return out.write_str(if f > 0.0 { "Infinity" } else { "-Infinity" });
    }

    // Shortest round-trip digits via the scientific form `d[.ddd]e±XX`; the
    // longest a finite f64 takes is 24 bytes (`-1.2345678901234567e-308`).
    let mut buf = StackText::<32>::new();
    write!(buf, "{f:e}")?;
    let s = buf.as_str();
    let e_idx = s.find('e').expect("{:e} always emits an 'e'");
    let exp: i32 = s[e_idx + 1..].parse().expect("{:e} exponent is an integer");
    buf.bytes[e_idx - 1] = even_on_a_tie(f, &buf.bytes[..e_idx], exp);

    let mantissa = &buf.as_str()[..e_idx];
    let (neg, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, mantissa),
    };

    let (int_part, frac_part) = match mantissa.find('.') {
        Some(dot) => (&mantissa[..dot], &mantissa[dot + 1..]),
        None => (mantissa, ""),
    };
    // Significant digits; the first digit has place value 10^exp.
    let digits = Digits(int_part, frac_part);

    if neg {
        out.write_char('-')?;
    }
    if (-4..=16).contains(&exp) {
        fixed_point(&digits, exp, out)
    } else {
        scientific(&digits, exp, out)
    }
}

/// The last digit the canonical form writes, where `mantissa` is a shortest
/// `[-]d[.ddd]` of a finite, non-zero `f` whose first digit has place value `10^exp`:
/// the even one where `f` is exactly halfway between that string and its neighbour,
/// and the digit as it stands everywhere else. Decided in integers.
///
/// A tie has 1 to 24 decimals, and `f` counted in units of its last digit ends in
/// exactly 2.5 or 7.5 (DECISIONS.md D24). So the two strings end in 2 and 3, or in 7
/// and 8, and differ in that digit alone.
fn even_on_a_tie(f: f64, mantissa: &[u8], exp: i32) -> u8 {
    let last = mantissa[mantissa.len() - 1];
    if last != b'3' && last != b'7' {
        return last;
    }
    let (mut digits, mut count) = (0u64, 0);
    for b in mantissa.iter().filter(|b| b.is_ascii_digit()) {
        digits = digits * 10 + u64::from(b - b'0');
        count += 1;
    }
    let decimals = count - 1 - exp;
    if !(1..=24).contains(&decimals) {
        return last;
    }

    // |f| = odd * 2^exp2.
    let bits = f.to_bits();
    let fraction = bits & ((1 << 52) - 1);
    let (significand, exp2) = match (bits >> 52) & 0x7ff {
        0 => (fraction, -1074),
        biased => (fraction | (1 << 52), biased as i32 - 1075),
    };
    let twos = significand.trailing_zeros();
    let (odd, exp2) = (significand >> twos, exp2 + twos as i32);

    // Halfway: 2 * |f| * 10^decimals is odd * 5^decimals, the odd number between the
    // doubles of the two digit strings.
    let fives = 5u64.pow(decimals as u32);
    let (even, halfway) = match last {
        b'3' => (b'2', 2 * digits - 1),
        _ => (b'8', 2 * digits + 1),
    };
    let tie = exp2 == -(decimals + 1) && u128::from(odd) * u128::from(fives) == u128::from(halfway);
    // The floats just below a power of two are twice as close, so the lower string may
    // name one of them: of the ties, only 2^-24 is such a float.
    let round_trips = odd > 1 || fives > 1 << 54;
    if tie && round_trips { even } else { last }
}

/// The significant digits, held as the two runs `{:e}` writes them in.
struct Digits<'a>(&'a str, &'a str);

impl Digits<'_> {
    fn len(&self) -> usize {
        self.0.len() + self.1.len()
    }

    /// The digits from position `from` to `to`, written.
    fn write<W: Write + ?Sized>(&self, from: usize, to: usize, out: &mut W) -> fmt::Result {
        let n = self.0.len();
        if from < n {
            out.write_str(&self.0[from..to.min(n)])?;
        }
        if to > n {
            out.write_str(&self.1[from.max(n) - n..to - n])?;
        }
        Ok(())
    }
}

fn zeros<W: Write + ?Sized>(n: usize, out: &mut W) -> fmt::Result {
    (0..n).try_for_each(|_| out.write_char('0'))
}

/// Lays significant digits out with a decimal point, where the first digit has
/// place value `10^exp` (`exp` in `[-4, 16]`).
fn fixed_point<W: Write + ?Sized>(digits: &Digits<'_>, exp: i32, out: &mut W) -> fmt::Result {
    let n = digits.len();
    if exp >= 0 {
        let int_len = (exp + 1) as usize;
        if n <= int_len {
            digits.write(0, n, out)?;
            zeros(int_len - n, out)
        } else {
            digits.write(0, int_len, out)?;
            out.write_char('.')?;
            digits.write(int_len, n, out)
        }
    } else {
        // exp < 0: `0.<(-exp-1) zeros><digits>`
        out.write_str("0.")?;
        zeros((-exp - 1) as usize, out)?;
        digits.write(0, n, out)
    }
}

/// Lays significant digits out as `d[.ddd]E±XX` with the .NET exponent conventions
/// (uppercase `E`, mandatory sign, ≥2 zero-padded exponent digits).
fn scientific<W: Write + ?Sized>(digits: &Digits<'_>, exp: i32, out: &mut W) -> fmt::Result {
    let n = digits.len();
    digits.write(0, 1, out)?;
    if n > 1 {
        out.write_char('.')?;
        digits.write(1, n, out)?;
    }
    let (sign, mag) = if exp < 0 { ('-', -exp) } else { ('+', exp) };
    write!(out, "E{sign}{mag:02}") // ≥2 digits, zero-padded
}

/// A text of at most `N` bytes, written on the stack; a write past `N` fails.
struct StackText<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> StackText<N> {
    fn new() -> Self {
        StackText {
            bytes: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).expect("only whole str slices are written")
    }
}

impl<const N: usize> Write for StackText<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        if end > N {
            return Err(fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

#[cfg(test)]
// The exact value of a float is what makes it a tie, so it is written out.
#[allow(clippy::excessive_precision)]
mod tests {
    use super::{even_on_a_tie, format_finite_double};

    /// Pins the canonical number form against the corpus divergence-zone values
    /// (the `metric-float-*` fixtures) plus a spread of fixed-point / scientific
    /// boundary cases.
    #[test]
    fn format_finite_double_matches_corpus() {
        let cases: &[(f64, &str)] = &[
            // Corpus divergence-zone (metric-float-*).
            (1e21, "1E+21"),
            (1e-7, "1E-07"),
            (0.30000000000000004, "0.30000000000000004"),
            (1.2345678901234568e17, "1.2345678901234568E+17"),
            (5e-324, "5E-324"), // smallest positive subnormal
            (-0.0, "0"),        // negative zero collapses
            // Fixed-point range [-4, 16].
            (0.0, "0"),
            (1.0, "1"),
            (100.0, "100"),
            (123.5, "123.5"),
            (0.5, "0.5"),
            (0.0001, "0.0001"), // exp = -4, last fixed-point value
            (-42.25, "-42.25"),
            // Scientific just outside the range.
            (0.00001, "1E-05"), // exp = -5, first scientific value
        ];
        for &(input, want) in cases {
            assert_eq!(
                format_finite_double(input),
                want,
                "format_finite_double({input})"
            );
        }
    }

    /// Phase 3277: a float exactly halfway between two shortest digit strings is
    /// written with the even last digit, as the reference writes it.
    #[test]
    fn a_tie_is_written_with_the_even_last_digit() {
        let cases: &[(f64, &str)] = &[
            (1065093477613301.25, "1065093477613301.2"),
            (-1065093477613301.25, "-1065093477613301.2"),
            (1065093477613301.75, "1065093477613301.8"),
            (3297602.24072265625, "3297602.2407226562"),
            // The tie with the most decimals, and the one that must not move: the
            // lower string of 2^-24 reads back as the float below it.
            (1.0 / 33554432.0, "2.9802322387695312E-08"),
            (1.0 / 16777216.0, "5.960464477539063E-08"),
            // Beside a tie, or a last 3 or 7 that is none.
            (0.3, "0.3"),
            (1125899906842625.3, "1125899906842625.2"),
            (1065093477613301.4, "1065093477613301.4"),
            (1.7, "1.7"),
        ];
        for &(input, want) in cases {
            let got = format_finite_double(input);
            assert_eq!(got, want, "format_finite_double({input:?})");
            assert_eq!(got.parse(), Ok(input), "{want} reads back");
        }
    }

    /// The rule itself, from either neighbour, so it does not rest on which of the two
    /// this toolchain's formatting writes.
    #[test]
    fn a_tie_is_settled_from_either_neighbour() {
        let (quarter, three_quarters) = (1065093477613301.25, 1065093477613301.75);
        assert_eq!(even_on_a_tie(quarter, b"1.0650934776133013", 15), b'2');
        assert_eq!(even_on_a_tie(quarter, b"1.0650934776133012", 15), b'2');
        assert_eq!(
            even_on_a_tie(three_quarters, b"1.0650934776133017", 15),
            b'8'
        );
        assert_eq!(
            even_on_a_tie(three_quarters, b"1.0650934776133018", 15),
            b'8'
        );
        assert_eq!(even_on_a_tie(-quarter, b"-1.0650934776133013", 15), b'2');
        // Beside a tie, not on one.
        assert_eq!(
            even_on_a_tie(1065093477613301.375, b"1.0650934776133013", 15),
            b'3'
        );
        assert_eq!(even_on_a_tie(5e-324, b"3", -324), b'3');
    }
}

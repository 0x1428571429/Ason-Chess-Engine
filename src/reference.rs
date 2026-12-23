//! bbpPairings, the C++ engine by Jeremy Bierema, for comparison.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

use crate::{report, Board, Color, Constraints, Error, Round};

extern "C" {
    fn op_pair_dutch(trf: *const c_char, out: *mut c_char, capacity: usize) -> c_int;
}

/// Pairs a raw TRF(x) report.
pub fn pair_trf(trf: &str) -> Result<Vec<Board>, Error> {
    let input = CString::new(trf).map_err(|_| Error::Engine("NUL byte in report".into()))?;
    let mut out = vec![0u8; 256 * 1024];
    // SAFETY: `input` is NUL-terminated, `out` is writable for `out.len()` bytes,
    // and the bridge catches every C++ exception.
    let status = unsafe { op_pair_dutch(input.as_ptr(), out.as_mut_ptr().cast(), out.len()) };
    let text = CStr::from_bytes_until_nul(&out)
        .map_err(|_| Error::Engine("unterminated engine output".into()))?
        .to_string_lossy();
    match status {
        0 => parse(&text),
        1 => Err(Error::NoValidPairing(text.into_owned())),
        _ => Err(Error::Engine(text.into_owned())),
    }
}

fn parse(text: &str) -> Result<Vec<Board>, Error> {
    let bad = || Error::Engine(format!("unexpected engine output: {text}"));
    text.lines()
        .skip(1)
        .map(|line| {
            let (white, black) = line.split_once(' ').ok_or_else(bad)?;
            let white = white.parse().map_err(|_| bad())?;
            let black: u32 = black.parse().map_err(|_| bad())?;
            Ok(Board { white, black: (black != 0).then_some(black) })
        })
        .collect()
}

/// Pairs the next round with the C++ engine.
pub fn pair_next(
    history: &[Vec<Round>],
    constraints: &Constraints,
    total_rounds: u32,
    first_color: Color,
) -> Result<Vec<Board>, Error> {
    pair_trf(&report(history, constraints, total_rounds, first_color))
}

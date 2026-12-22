//! @off: fstar, lean, coq, ssprove, legacy-lean
//! @cli: into proverif --result-errors --keep-trait-calls core::convert::TryFrom::**
//!
//! A kept call to a library trait requires the supplied model even when the
//! bundled libraries define the same trait method.

#[hax_lib::proverif::before(
    "event KeptConversion(bitstring).
letfun core__convert__TryFrom__try_from__hax_kept(x: bitstring) =
  event KeptConversion(x);
  let (=nat_0) = x in hax_result_err(x) else hax_result_ok(x)."
)]
#[hax_lib::proverif::replace_body("event KeptConversion(${x}); ${x}")]
fn record(x: u8) -> u8 {
    x
}

struct Parsed(u8);
struct ParseError;

impl TryFrom<u8> for Parsed {
    type Error = ParseError;

    fn try_from(x: u8) -> Result<Self, Self::Error> {
        if x == 0 {
            Err(ParseError)
        } else {
            Ok(Parsed(record(x)))
        }
    }
}

fn convert<T: TryFrom<u8>>(x: u8) -> Result<T, T::Error> {
    T::try_from(x)
}

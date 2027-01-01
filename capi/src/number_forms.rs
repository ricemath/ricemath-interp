//! Allocation-free exact inputs for grid validation and interval selection.
use super::{Fault, RmInterpErrorDetail, core_code, fault_of, finish, null};
use core::mem::size_of;
use ricemath_interp::{Error, ExactNumber};

/// A signed rational input. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator; negative denominators are accepted.
    pub den: i64,
}

trait Number: Copy {
    fn real(self) -> Option<f64>;
}

impl Number for i64 {
    fn real(self) -> Option<f64> {
        self.to_f64()
    }
}

impl Number for RmRatio {
    fn real(self) -> Option<f64> {
        if self.den == 0 {
            None
        } else if self.num.checked_rem(self.den) == Some(0) {
            self.num.checked_div(self.den)?.to_f64()
        } else {
            (self.num, self.den).to_f64()
        }
    }
}

fn convert<T: Number>(value: T, name: &'static str) -> Result<f64, Error> {
    value.real().ok_or(Error::InvalidInput {
        name,
        reason: "must have a nonzero denominator and an integer exactly representable in f64",
    })
}

// The caller provides a readable aligned array, even when n is zero.
unsafe fn inputs<'a, T>(
    pointer: *const T,
    n: usize,
    name: &'static str,
    names: &[&str],
) -> Result<&'a [T], Fault> {
    if pointer.is_null() {
        return null(name, names).map(|()| &[][..]);
    }
    if n > isize::MAX as usize / size_of::<T>() {
        let error = Error::InvalidInput {
            name: "n",
            reason: "is too large",
        };
        return Err(fault_of(&error, core_code(&error, names)));
    }
    // SAFETY: the caller guarantees readable aligned storage; null and length were checked.
    Ok(unsafe { core::slice::from_raw_parts(pointer, n) })
}

fn validate<T: Number>(values: &[T], minimum: usize, grid: bool) -> Result<(), Error> {
    let name = if grid { "x" } else { "v" };
    if values.len() < minimum {
        return Err(Error::TooFewPoints {
            name,
            count: values.len(),
            needed: minimum,
        });
    }
    let mut previous = None;
    for (index, &item) in values.iter().enumerate() {
        let value = convert(item, name)?;
        if grid && previous.is_some_and(|last| value <= last) {
            return Err(Error::NotIncreasing { name, index });
        }
        previous = Some(value);
    }
    Ok(())
}

fn locate<T: Number>(values: &[T], point: T) -> Result<usize, Error> {
    validate(values, 2, true)?;
    let point = convert(point, "t")?;
    let mut interval = 0;
    for (index, &item) in values.iter().enumerate().skip(1).take(values.len() - 2) {
        if convert(item, "x")? > point {
            break;
        }
        interval = index;
    }
    Ok(interval)
}

mod generated;
pub use generated::*;

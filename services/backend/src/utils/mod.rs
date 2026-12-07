mod base64;
mod dates;
pub mod gpx;
mod hash;
mod id;
pub mod metrics;
mod requests;
pub mod sentry;
mod strings;
pub use base64::*;
pub use dates::*;
pub use gpx::*;
pub use hash::*;
pub use id::*;
pub use requests::*;
pub use strings::*;

pub fn fix_circumference(value: Option<f64>) -> Option<f64> {
    let mut value: f64 = value?;

    if value.fract() == 0.0 && value > 3.0 {
        value /= 100.0;
    }

    Some(value)
}

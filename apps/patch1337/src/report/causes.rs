use std::error::Error;
use std::iter;

/// An error and everything that caused it, on one line.
pub(super) fn causes(error: &(dyn Error + 'static)) -> String {
    iter::successors(Some(error), |&error| error.source())
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ")
}

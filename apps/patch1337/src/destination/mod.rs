//! Writing of a destination file in place, with a copy of what it held by default.

mod backup;
mod constants;
mod created_file;
mod destination_kind;
mod error;
mod existing_destination;
#[cfg(any(unix, test))]
mod grant;
mod held_file;
mod lock;
mod opened_destination;
mod written;

pub use error::DestinationError;
pub use existing_destination::ExistingDestination;
pub use opened_destination::OpenedDestination;
pub use written::Written;

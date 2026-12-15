//! The voigic core. The desktop app and the command line both use it.
//!
//! The code lives in slices, one for each outcome. `features` holds the business outcomes and
//! `integrations` holds one slice for each outside program or library, and `shared` holds
//! building blocks with no business knowledge.

pub mod features;
pub mod integrations;
pub mod shared;

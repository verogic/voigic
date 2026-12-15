//! The voigic core. The desktop app and the command line both use it.
//!
//! The code lives in slices, one for each outcome. `features` holds the business outcomes and
//! `integrations` holds one slice for each outside program or library. Milestone 0: the slices
//! exist and hold no behaviour.

pub mod features;
pub mod integrations;

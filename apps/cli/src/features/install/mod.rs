//! `voigic install`: fetches the pinned runtimes, with the user's consent.

mod install_arguments_contract;
mod install_handler;
mod parse_install_arguments_algorithm;

pub use install_handler::run;

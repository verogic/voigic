//! `voigic doctor`: what voigic found on this computer, and the device check.

mod doctor_arguments_contract;
mod doctor_handler;
mod parse_doctor_arguments_algorithm;

pub use doctor_handler::run;

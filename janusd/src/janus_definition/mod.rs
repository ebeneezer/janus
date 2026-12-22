// SPDX-License-Identifier: GPL-3.0-or-later
//! Validation for definitions saved by their owning server.
mod calendar;
#[cfg(test)]
mod calendar_tests;
mod cron;
mod header;
mod model;
#[cfg(test)]
mod tests;
mod validate;
pub(crate) use calendar::Calendar;
pub(crate) use model::{Action, Definition, Item};

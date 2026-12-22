// SPDX-License-Identifier: GPL-3.0-or-later
//! Validation for definitions saved by their owning server.
mod model;
mod validate;
#[cfg(test)]
mod tests;
pub(crate) use model::Definition;

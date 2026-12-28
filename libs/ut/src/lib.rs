//! Utility macros.
//!
//! ### Available macros
//! + [`ut_note`]
//! + [`ut_time`]
//! + [`ut_view`]
//! + [`ut_out`]
//! + [`ut_outln`]
//! + [`ut_outerr`]
//! + [`ut_outerrln`]
//!
//! All macros are disabled by default. When disabled, they expand to `()` and
//! do not evaluate their arguments. `ut_time!` still evaluates the timed
//! expression and returns its value, but does not evaluate its label.
//!
//! ### Available features
//! + `ut_on` -> enables all macros (`view_on`, `note_on`, `time_on`, `out_on`)
//! + `dbg_on` -> enables `view_on`, `note_on`, `time_on`
//! + `out_on` -> enables `ut_out`, `ut_outln`, `ut_outerr`, `ut_outerrln`
//! + `note_on` -> enables `ut_note`
//! + `time_on` -> enables `ut_time`
//! + `view_on` -> enables `ut_view`
//!
//! Features are positive and additive. To disable a macro, leave its feature
//! unset (or build without the feature that enabled it).
//!
//! ### Setup
//! ```toml
//! [features]
//! default = []
//! all_on = ["ut/ut_on"]
//! ```

pub mod note;
pub mod out;
pub mod time;
pub mod view;

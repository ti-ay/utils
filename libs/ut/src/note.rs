//! Note macro for prefixed debug messages.

/// Prints a message with a prefix to stderr.
///
/// Disabled by default; disabled calls do not evaluate their arguments.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_note = ["ut/note_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_note;
/// ut_note!("Hello world!");
/// // [NOTE] Hello world!
/// ```
#[cfg(feature = "note_on")]
#[macro_export]
macro_rules! ut_note {
    ($($args:tt)*) => {{
        $crate::note::__internal_print_note(format_args!($($args)*));
    }};
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "note_on"))]
#[macro_export]
macro_rules! ut_note {
    ($($args:tt)*) => {
        ()
    };
}

#[cfg(feature = "note_on")]
#[doc(hidden)]
#[inline(always)]
pub fn __internal_print_note(_args: std::fmt::Arguments) {
    std::eprintln!("[NOTE] {}", _args);
}

//! Holds the internal method [`crate::note::__internal_print_note`].

/// Prints a message with a prefix.
/// Default is disabled.
/// Prints to stderr.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_note = ["ut/note_on"]
/// dont_print_note = ["ut/note_off"]
/// ```
/// ### Examples
/// ```ignore
/// use ut::ut_note;
/// ut_note!("Hello world!");
/// // [NOTE] Hello world!
/// ```
#[cfg(feature = "note_on")]
#[macro_export]
macro_rules! ut_note {
    ($($args:tt)*) => {
        $crate::note::__internal_print_note(format_args!($($args)*));
    };
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "note_on"))]
#[macro_export]
macro_rules! ut_note {
    ($($args:tt)*) => {
        ()
    };
}

#[inline(always)]
pub fn __internal_print_note(_args: std::fmt::Arguments) {
    #[cfg(feature = "note_on")]
    {
        std::eprintln!("[NOTE] {}", _args);
    }
}

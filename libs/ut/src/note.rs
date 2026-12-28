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
#[cfg(all(feature = "note_on", not(feature = "note_off")))]
#[macro_export]
macro_rules! ut_note {
    ($($args:tt)*) => {
        $crate::note::__internal_print_note(format_args!($($args)*));
    };
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(all(feature = "note_on", not(feature = "note_off"))))]
#[macro_export]
macro_rules! ut_note {
    ($($args:tt)*) => {
        ()
    };
}

#[inline(always)]
pub fn __internal_print_note(_args: std::fmt::Arguments) {
    #[cfg(all(feature = "note_on", feature = "note_off"))]
    compile_error!("Cannot use both 'note_on' and 'note_off' for the macro 'ut_note'");

    #[cfg(all(feature = "note_on", not(feature = "note_off")))]
    {
        std::eprintln!("[NOTE] {}", _args);
    }
}

//! Output macros for stdout and stderr.

/// Prints a message without a newline to stdout.
/// After the message stdout is flushed.
/// Disabled by default; disabled calls do not evaluate their arguments.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_out = ["ut/out_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_out;
/// ut_out!("Hello world!");
/// ut_out!("Hello world!");
/// // Hello world!Hello world!
/// ```
#[cfg(feature = "out_on")]
#[macro_export]
macro_rules! ut_out {
    ($($args:tt)*) => {{
        $crate::out::__internal_print_out(format_args!($($args)*), false);
    }};
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "out_on"))]
#[macro_export]
macro_rules! ut_out {
    ($($args:tt)*) => {
        ()
    };
}

/// Prints a message with a newline to stdout.
/// After the message stdout is flushed.
/// Disabled by default; disabled calls do not evaluate their arguments.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_out = ["ut/out_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_outln;
/// ut_outln!("Hello world!");
/// ut_outln!("Hello world!");
/// // Hello world!
/// // Hello world!
/// ```
#[cfg(feature = "out_on")]
#[macro_export]
macro_rules! ut_outln {
    ($($args:tt)*) => {{
        $crate::out::__internal_print_out(format_args!($($args)*), true);
    }};
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "out_on"))]
#[macro_export]
macro_rules! ut_outln {
    ($($args:tt)*) => {
        ()
    };
}

/// Prints a message without a newline to stderr.
/// After the message stderr is flushed.
/// Disabled by default; disabled calls do not evaluate their arguments.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_err = ["ut/out_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_outerr;
/// ut_outerr!("Hello world!");
/// ut_outerr!("Hello world!");
/// // Hello world!Hello world!
/// ```
#[cfg(feature = "out_on")]
#[macro_export]
macro_rules! ut_outerr {
    ($($args:tt)*) => {{
        $crate::out::__internal_print_outerr(format_args!($($args)*), false);
    }};
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "out_on"))]
#[macro_export]
macro_rules! ut_outerr {
    ($($args:tt)*) => {
        ()
    };
}

/// Prints a message with a newline to stderr.
/// After the message stderr is flushed.
/// Disabled by default; disabled calls do not evaluate their arguments.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_err = ["ut/out_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_outerrln;
/// ut_outerrln!("Hello world!");
/// ut_outerrln!("Hello world!");
/// // Hello world!
/// // Hello world!
/// ```
#[cfg(feature = "out_on")]
#[macro_export]
macro_rules! ut_outerrln {
    ($($args:tt)*) => {{
        $crate::out::__internal_print_outerr(format_args!($($args)*), true);
    }};
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "out_on"))]
#[macro_export]
macro_rules! ut_outerrln {
    ($($args:tt)*) => {
        ()
    };
}

#[cfg(feature = "out_on")]
#[doc(hidden)]
pub fn __internal_print_out(_args: std::fmt::Arguments, _newline: bool) {
    use std::io::Write;
    let mut stdout = std::io::stdout();
    if _newline {
        let _ = writeln!(stdout, "{}", _args);
    } else {
        let _ = write!(stdout, "{}", _args);
    }
    let _ = stdout.flush();
}

#[cfg(feature = "out_on")]
#[doc(hidden)]
pub fn __internal_print_outerr(_args: std::fmt::Arguments, _newline: bool) {
    use std::io::Write;
    let mut stderr = std::io::stderr();
    if _newline {
        let _ = writeln!(stderr, "{}", _args);
    } else {
        let _ = write!(stderr, "{}", _args);
    }
    let _ = stderr.flush();
}

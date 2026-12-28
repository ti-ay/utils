//! View macro for inspecting values.

/// Prints the value with a description or the code itself to stderr.
/// The value is borrowed, not moved.
///
/// Disabled by default; disabled calls do not evaluate their arguments.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_view = ["ut/view_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_view;
/// ut_view!("This is a test", 5);
/// // [VIEW] "This is a test" => 5
/// ut_view!(5);
/// // [VIEW] "5" => 5
/// ```
#[cfg(feature = "view_on")]
#[macro_export]
macro_rules! ut_view {
    ($desc:expr, $val:expr) => {{
        $crate::view::__internal_print_view($desc, &$val);
    }};

    ($val:expr) => {{
        $crate::view::__internal_print_view(stringify!($val), &$val);
    }};
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "view_on"))]
#[macro_export]
macro_rules! ut_view {
    ($($args:tt)*) => {
        ()
    };
}

#[cfg(feature = "view_on")]
#[doc(hidden)]
#[inline(always)]
pub fn __internal_print_view<T>(_desc: &str, _value: &T)
where
    T: std::fmt::Debug,
{
    eprintln!("[VIEW] \"{}\" => {:?}", _desc, _value);
}

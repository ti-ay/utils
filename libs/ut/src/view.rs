//! Holds the internal method [`crate::view::__internal_print_view`].

/// Prints the value with a description or the code itself.
/// Default is disabled.
/// Prints to stderr.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_view = ["ut/view_on"]
/// dont_print_view = ["ut/view_off"]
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
    ($desc:expr, $val:expr) => {
        $crate::view::__internal_print_view($desc, &$val);
    };

    ($val:expr) => {
        $crate::ut_view!(stringify!($val), $val);
    };
}

/// Disabled expansion: does not evaluate arguments and expands to nothing.
#[cfg(not(feature = "view_on"))]
#[macro_export]
macro_rules! ut_view {
    ($($args:tt)*) => {
        ()
    };
}

#[inline(always)]
pub fn __internal_print_view<T>(_desc: &str, _value: &T)
where
    T: std::fmt::Debug,
{
    #[cfg(feature = "view_on")]
    {
        eprintln!("[VIEW] \"{}\" => {:?}", _desc, _value);
    }
}

//! Timing macro for measuring execution time.

/// Prints the time it took to execute a code block with a variable metric from seconds to microseconds.
/// Prints to stderr.
///
/// Disabled by default; disabled calls still evaluate the timed expression and
/// return its value, but do not evaluate the label or print timing information.
///
/// ### Setup
/// ```toml
/// [features]
/// default = []
/// print_time = ["ut/time_on"]
/// ```
///
/// ### Examples
/// ```ignore
/// use ut::ut_time;
/// let _ = ut_time!(fib(40));
/// // [TIME] [fib(40)] took: 570 ms
/// let _ = ut_time!("Fibonacci of 40", fib(40));
/// // [TIME] [Fibonacci of 40] took: 570 ms
/// ```
#[cfg(feature = "time_on")]
#[macro_export]
macro_rules! ut_time {
    ($label:expr, $code:expr) => {{
        let __ut_label = $label;
        let __ut_start = ::std::time::Instant::now();
        let __ut_result = $code;
        $crate::time::__internal_print_time(__ut_label, __ut_start.elapsed());
        __ut_result
    }};

    ($code:expr) => {{
        let __ut_start = ::std::time::Instant::now();
        let __ut_result = $code;
        $crate::time::__internal_print_time(stringify!($code), __ut_start.elapsed());
        __ut_result
    }};
}

/// Disabled expansion: evaluates the timed expression once and returns its
/// value without evaluating the label or printing timing information.
#[cfg(not(feature = "time_on"))]
#[macro_export]
macro_rules! ut_time {
    ($label:expr, $code:expr) => {{ $code }};

    ($code:expr) => {{ $code }};
}

#[cfg(feature = "time_on")]
#[doc(hidden)]
#[inline(always)]
pub fn __internal_print_time(_label: &str, _duration: std::time::Duration) {
    eprintln!("[TIME] [{}] took: {}", _label, format_duration(_duration));
}

#[cfg(feature = "time_on")]
fn format_duration(duration: std::time::Duration) -> String {
    if duration < std::time::Duration::from_millis(1) {
        let micros = duration.as_micros();
        if micros == 0 {
            format!("{} ns", duration.as_nanos())
        } else {
            format!("{} μs", micros)
        }
    } else if duration < std::time::Duration::from_secs(1) {
        format!("{} ms", duration.as_millis())
    } else {
        format!("{:.2} s", duration.as_secs_f64())
    }
}

#[cfg(all(test, feature = "time_on"))]
mod tests {
    use super::format_duration;
    use std::time::Duration;

    #[test]
    fn formats_durations_at_cutoffs() {
        assert_eq!(format_duration(Duration::ZERO), "0 ns");
        assert_eq!(format_duration(Duration::from_nanos(500)), "500 ns");
        assert_eq!(format_duration(Duration::from_micros(250)), "250 μs");
        assert_eq!(format_duration(Duration::from_millis(1)), "1 ms");
        assert_eq!(format_duration(Duration::from_millis(999)), "999 ms");
        assert_eq!(format_duration(Duration::from_secs(1)), "1.00 s");
        assert_eq!(format_duration(Duration::from_millis(9500)), "9.50 s");
        assert_eq!(format_duration(Duration::from_secs(12)), "12.00 s");
    }
}

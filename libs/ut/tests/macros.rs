use std::cell::Cell;

#[test]
fn time_returns_the_expression_value() {
    assert_eq!(ut::ut_time!(1 + 2), 3);
    assert_eq!(ut::ut_time!("answer", 40 + 2), 42);
}

#[test]
fn time_evaluates_the_expression_once() {
    let calls = Cell::new(0);
    let result = ut::ut_time!({
        calls.set(calls.get() + 1);
        7
    });
    assert_eq!(result, 7);
    assert_eq!(calls.get(), 1);
}

#[test]
fn time_preserves_return_semantics() {
    fn early() -> i32 {
        ut::ut_time!({
            if true {
                return 1;
            }
            0
        });
        2
    }

    fn question_mark() -> Result<i32, std::num::ParseIntError> {
        let value = ut::ut_time!("parse", "42".parse::<i32>()?);
        Ok(value)
    }

    assert_eq!(early(), 1);
    assert_eq!(question_mark().unwrap(), 42);
}

#[cfg(not(feature = "time_on"))]
#[test]
fn disabled_time_does_not_evaluate_label() {
    let calls = Cell::new(0);
    let _label = || {
        calls.set(calls.get() + 1);
        "label"
    };
    assert_eq!(ut::ut_time!(_label(), 1 + 2), 3);
    assert_eq!(calls.get(), 0);
}

#[test]
fn view_does_not_move_its_argument() {
    let value = String::from("hello");
    ut::ut_view!(value);
    ut::ut_view!("described", value);
    assert_eq!(value, "hello");
}

#[cfg(not(feature = "note_on"))]
#[test]
fn disabled_note_does_not_evaluate_arguments() {
    let calls = Cell::new(0);
    let side_effect = || {
        calls.set(calls.get() + 1);
        0
    };
    ut::ut_note!("value: {}", side_effect());
    assert_eq!(calls.get(), 0);
    let _ = &side_effect;
}

#[cfg(not(feature = "view_on"))]
#[test]
fn disabled_view_does_not_evaluate_arguments() {
    let calls = Cell::new(0);
    let side_effect = || {
        calls.set(calls.get() + 1);
        0
    };
    ut::ut_view!(side_effect());
    ut::ut_view!("value", side_effect());
    assert_eq!(calls.get(), 0);
    let _ = &side_effect;
}

#[cfg(not(feature = "out_on"))]
#[test]
fn disabled_out_macros_do_not_evaluate_arguments() {
    let calls = Cell::new(0);
    let side_effect = || {
        calls.set(calls.get() + 1);
        0
    };
    ut::ut_out!("{}", side_effect());
    ut::ut_outln!("{}", side_effect());
    ut::ut_outerr!("{}", side_effect());
    ut::ut_outerrln!("{}", side_effect());
    assert_eq!(calls.get(), 0);
    let _ = &side_effect;
}

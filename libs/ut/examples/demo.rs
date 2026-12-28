use ut::{ut_note, ut_outerrln, ut_outln, ut_time, ut_view};

fn fib(n: u64) -> u64 {
    match n {
        0 | 1 => n,
        _ => fib(n - 1) + fib(n - 2),
    }
}

fn main() {
    ut_note!("Starting heavy computation");

    let _result = ut_time!({
        let val = fib(30);
        ut_view!(val);
        val
    });

    ut_outln!("Calculation finished: {}", _result);
    ut_outerrln!("stderr output works too");
    let _ = _result;
}

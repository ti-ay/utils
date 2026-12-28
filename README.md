# ut (Utility Macros)

`ut` provides a suite of utility macros for debug and output operations.
All macros are disabled by default and enabled via Cargo features.
When a macro is disabled, it expands to `()` and does not evaluate its arguments.
`ut_time!` still evaluates the timed expression and returns its value, but does
not evaluate its label.

## Macros

| Macro | Stream | Description |
| :--- | :--- | :--- |
| `ut_note` | stderr | Quick annotations or breadcrumbs in your code. |
| `ut_time` | stderr | Measures the execution time of a block or expression. |
| `ut_view` | stderr | Inspects variables and expressions (similar to `dbg!`). |
| `ut_out` | stdout | Standard output printing. |
| `ut_outln` | stdout | Standard output printing with a newline. |
| `ut_outerr` | stderr | Standard error printing. |
| `ut_outerrln` | stderr | Standard error printing with a newline. |

---

## Feature Flag System

`ut` uses positive, opt-in feature flags. All macros are disabled by default.
Cargo features are additive, so there are no `*_off` features: to disable a
macro, do not enable its feature (or build without the feature set that enables
it).

### Feature Hierarchy

* **Global Toggles:**
    * `ut_on`: Enables all macros (`view_on`, `note_on`, `time_on`, `out_on`).
* **Group Toggles:**
    * `dbg_on`: Enables debug macros: `view_on`, `note_on`, and `time_on`.
    * `out_on`: Enables output macros: `ut_out`, `ut_outln`, `ut_outerr`, and `ut_outerrln`.
* **Individual Toggles:**
    * `note_on`
    * `time_on`
    * `view_on`
    * `out_on` (controls all four output macros)

---

## Example

`libs/ut/examples/demo.rs` contains a runnable example:

```rust
use ut::{ut_note, ut_outerrln, ut_outln, ut_time, ut_view};

fn fib(n: u64) -> u64 {
    match n {
        0 | 1 => n,
        _ => fib(n - 1) + fib(n - 2),
    }
}

fn main() {
    ut_note!("Starting heavy computation");

    let result = ut_time!({
        let val = fib(30);
        ut_view!(val);
        val
    });

    ut_outln!("Calculation finished: {}", result);
    ut_outerrln!("stderr output works too");
    let _ = result;
}
```

Run it from the workspace root with all macros enabled:

```bash
cargo run -p ut --example demo --features ut_on
```

Example output:

```
[NOTE] Starting heavy computation
[VIEW] "val" => 832040
[TIME] [{ let val = fib(30); ut_view!(val); val }] took: 16 ms
Calculation finished: 832040
stderr output works too
```

---

## Setup

Add the dependency to your `Cargo.toml`, then define whatever consumer-side
feature sets you want:

```toml
[dependencies]
ut = { git = "https://github.com/ti-ay/utils", package = "ut" }

[features]
default = []
all_on = ["ut/ut_on"]
```

Then enable your feature set when building:

```bash
cargo run -p your-app -F all_on
```

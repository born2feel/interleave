use interleave_lab::orders::{CASES, Policy, matrix, run};
use std::process::ExitCode;

const USAGE: &str = "Usage: interleave demo
       interleave check <v1|v2|rolling|rollback> [--bridge]
       interleave sweep [--bridge]";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut args: Vec<_> = args.iter().map(String::as_str).collect();
    let policy = if args.last() == Some(&"--bridge") {
        args.pop();
        Policy::Bridge
    } else {
        Policy::Rename
    };

    let passed = match args.as_slice() {
        ["demo"] if policy == Policy::Rename => {
            println!("Request 42 | expected exactly one order\n");
            println!("{:<12}  {:<12}  Bridge", "Scenario", "Rename");
            for (name, case) in CASES {
                let result = |policy| {
                    let out = run(case, policy);
                    format!(
                        "{} ({})",
                        if out.passed() { "PASS" } else { "FAIL" },
                        out.orders
                    )
                };
                println!(
                    "{name:<12}  {:<12}  {}",
                    result(Policy::Rename),
                    result(Policy::Bridge)
                );
            }
            println!(
                "\nCounts are committed orders. Run 'interleave check rolling' for the trace."
            );
            return ExitCode::SUCCESS;
        }
        ["check", name] => {
            let Some((_, case)) = CASES.into_iter().find(|(key, _)| key == name) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let outcome = run(case, policy);
            println!("{name} / {policy:?} / request 42");
            for line in &outcome.trace {
                println!("{line}");
            }
            println!(
                "{}  expected 1 order, got {}",
                if outcome.passed() { "PASS" } else { "FAIL" },
                outcome.orders
            );
            outcome.passed()
        }
        ["sweep"] => {
            let mut total = 0;
            let mut failed = 0;
            for case in matrix() {
                total += 1;
                if !run(case, policy).passed() {
                    failed += 1;
                }
            }
            println!("{policy:?}: {failed}/{total} scenarios failed");
            failed == 0
        }
        ["--help" | "-h"] if policy == Policy::Rename => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

use interleave_lab::orders::{CASES, Policy, Scenario, matrix, run};
use std::process::ExitCode;

const USAGE: &str = "Usage: interleave demo
       interleave check <v1|v2|rolling|rollback|case-id> [--bridge]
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
            let Some(case) = CASES
                .into_iter()
                .find_map(|(key, case)| (key == *name).then_some(case))
                .or_else(|| Scenario::from_id(name))
            else {
                eprintln!("Unknown case. Try 'rolling' or 'v1-v2-t3-ab-lost'.\n{USAGE}");
                return ExitCode::from(2);
            };
            let outcome = run(case, policy);
            println!("{} / {policy:?} / request 42", case.id());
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
            let mut first_failure = None;
            for case in matrix() {
                total += 1;
                if !run(case, policy).passed() {
                    failed += 1;
                    first_failure.get_or_insert(case);
                }
            }
            println!("{policy:?}: {failed}/{total} scenarios failed");
            if let Some(case) = first_failure {
                let flag = if policy == Policy::Bridge {
                    " --bridge"
                } else {
                    ""
                };
                println!("First failure: interleave check {}{flag}", case.id());
            }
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

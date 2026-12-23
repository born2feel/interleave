# Interleave roadmap

**Goal** — A developer can take a failed rollout check from CI, reproduce it locally and show that a proposed fix prevents the same failure during both upgrade and rollback.

Our first users are Rust maintainers changing a wire format, stored record or retry policy. For the first alpha they supply two versioned handlers and a small scenario. Supporting arbitrary executables is outside this plan.

## Starting point · 0.0.1

- [x] Run a deterministic virtual clock with FIFO ties.
- [x] Show a duplicate order that appears only when a retry crosses incompatible versions.
- [x] Compare a direct key rename with a compatibility bridge in both directions.
- [x] Enumerate 112 schedules and test CLI exit codes.
- [x] Define a CI workflow for Linux and Windows.
- [x] Verify the [first hosted CI run](https://github.com/born2feel/interleave/actions/runs/51463680402) on Linux and Windows.

## Delivery plan

Estimates assume one developer working 12–18 focused hours per week. Windows are cumulative from kickoff. Re-estimate after each gate. A version is earned by the exit check, independent of the calendar.

| Target | Window | Deliverable | Release gate |
| --- | --- | --- | --- |
| **0.1 · Replay** | Weeks 1–2 | Stable case IDs, structured events, versioned failure file, CLI replay | A clean checkout reproduces the same event list and violation from a saved case. Unknown schema versions fail clearly. |
| **0.2 · Two workloads** | Weeks 3–5 | Separate the runner from the order model. Add a writer/reader with an evolving message format. | Both workloads share one runner with no workload-specific branches in the scheduler. Both have a failing transition and a passing repair. |
| **0.3 · Deployment plans** | Weeks 6–8 | Explicit node versions, ordered upgrades, pauses, rollback and restart with retained state | A three-node fixture passes on homogeneous releases. The runner finds and replays a failure during a partial upgrade and during rollback. |
| **0.4 · Fault exploration** | Weeks 9–12 | Bounded delay, drop, duplication and restart schedules. Compare old, mixed and new runs against one workload. | Run a fixed corpus in CI. Every failure includes its exact inputs and a replay command. A repeated run has identical ordered results. |
| **0.5 · Reduction** | Weeks 13–16 | Remove irrelevant operations and faults while preserving a named violation | A golden trace shrinks. Removing any remaining single optional event breaks validity or loses the original failure signature. |
| **0.6 · Review experience** | Weeks 17–20 | Standalone HTML timeline, worker versions, side-by-side traces and CI artifact upload | A reviewer can open the report offline, find the first differing application event and replay the attached case. |
| **1.0 · Conditional** | Months 6–8+ | Documented adapter API, compatibility policy, reproducible benchmarks and migration guide | Two independent consumers integrate without editing the engine. A fresh machine can run the published examples and replay the compatibility corpus. |

**Next up** — [Sprint 01 with six issue-ready tasks](docs/sprint-01.md).

## How we measure progress

| Signal | Baseline | Checkpoint |
| --- | --- | --- |
| Coverage of upgrade boundaries | One synthetic workload, two workers | Two workloads and an independently supplied fixture before expanding the API |
| Failure reproduction | Fixed input repeats in one process | Compare parsed event sequences across two fresh processes on Linux and Windows |
| Detection quality | Rename fails 24/112, bridge fails 0/112 | Every new fixture pairs a known violation with a passing repair and homogeneous controls |
| Cost | Unmeasured | Record toolchain, CPU, build mode, corpus, runs per second, peak memory and artifact size before optimizing |

## Decisions to revisit

- **After 0.1** — Ask a Rust maintainer to reproduce one case from the file alone. Record every undocumented step.
- **After 0.2** — Try a real compatibility change supplied by another project. If the adapter requires rewriting business logic, simplify it before adding more faults.
- **After 0.3** — Decide whether an existing simulator should provide transport or disk behavior. Keep the deployment plan and the failure format independent of that choice.
- **After 0.6** — Consider a browser sandbox or a Raft example if it answers a concrete question from users. Neither blocks the CLI.

## Guardrails

1. A seed is useful for exploration. A portable reproduction also needs the concrete schedule, workload identity, configuration and semantics version.
2. A failure is actionable only when it identifies the invariant, the operation and the observed outcome. A crash in the runner is a separate error.
3. A passing bounded sweep does not certify all possible deployments.
4. Keep examples synthetic and local. Never put production request bodies, credentials or private identifiers in a fixture.

[Repository overview](README.md) · [Current design](docs/design.md)

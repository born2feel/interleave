# Sprint 01 · Take a failure home

**Milestone 0.1** · 2 weeks · estimated 21–30 hours

A developer downloads one file from CI and recreates a duplicate order locally. The final demo starts with an empty working directory apart from a checkout and that file.

Track the six issues in the [v0.1 milestone](https://github.com/born2feel/interleave/milestone/1). Only checked items are implemented on this branch.

| ID | Issue title | Estimate | Depends on |
| --- | --- | --- | --- |
| IL-01 | Give every schedule a stable ID | 2–3 h | — |
| IL-02 | Keep typed events separate from terminal output | 4–5 h | — |
| IL-03 | Specify the v1 case format and validation errors | 3–4 h | IL-01, IL-02 |
| IL-04 | Export one failing case without overwriting user files | 3–5 h | IL-03 |
| IL-05 | Replay a case and detect divergence | 5–7 h | IL-04 |
| IL-06 | Exercise the round trip on Linux and Windows | 4–6 h | IL-05 |

### IL-01 · Give every schedule a stable ID

Derive the ID from direction, switch tick, both routes and reply outcome. Keep the policy in the experiment metadata so the same ID compares both policies.

- [x] Test all 112 IDs for uniqueness and stable round trips.
- [x] Change enumeration order in a test and verify the mapping stays identical.
- [x] Print a failing ID in the sweep summary and run it directly from the CLI.

### IL-02 · Keep typed events separate from terminal output

Replace the strings in `Outcome.trace` with typed events. Retain the current readable view as a renderer.

- [ ] Capture tick, within-tick order, event kind, affected worker and version where applicable.
- [ ] Assign a stable name to the invariant, `orders.one_per_request`.
- [ ] Test logical events separately from display text. Preserve the current four demo outcomes.

### IL-03 · Specify the v1 case format and validation errors

Write a short format document and a hand-reviewed JSON fixture before settling the serialization API.

- [ ] Include schema version, engine semantics, workload revision, case inputs, policy, ordered events and expected signature.
- [ ] Bound file size, event count and numeric ranges. Reject unsupported versions, unknown operations and inconsistent case IDs.
- [ ] Decide whether to add a JSON library in a small design note. No executable input, remote fetching or filesystem paths inside a case.

### IL-04 · Export one failing case

Proposed command: `interleave check rolling --save failure.json`.

- [ ] A failed check writes a validated file and exits 1. A passing run creates no failure file.
- [ ] Refuse to overwrite an existing file. Report write failures separately from a violated invariant.
- [ ] Verify equal inputs yield equal bytes on repeated export without wall-clock timestamps.

### IL-05 · Replay a case and detect divergence

Proposed command: `interleave replay failure.json`.

- [ ] Rebuild initial state and execute the input. Compare observed events and the final invariant with the recorded result.
- [ ] Exit 1 for a reproduced violation, 2 for invalid input and 3 for divergence. Identify the first differing event on divergence.
- [ ] Run the original input with the bridge policy in a separate comparison mode. Label this as a new run.
- [ ] Test a truncated file, altered expected event, unknown version and a valid reproduction.

### IL-06 · Exercise the round trip on Linux and Windows

- [ ] Export on one platform and replay the artifact on the other in separate processes.
- [ ] Keep one small reviewed case in the repository. Check that upgrading the code preserves it or reports an explicit incompatibility.
- [ ] Update the README with verified commands and attach a sample case to the first alpha release.

**Review gate** — Show the original duplicate, move its file, reproduce it, compare the repair and explain what changes if the switch and retry share a tick. Re-estimate milestone 0.2 using actual hours.

[Roadmap](../ROADMAP.md) · [Current design](design.md)

---
name: Workload proposal
about: Suggest a version transition that Interleave should model
title: ""
---

## What changes between versions?

Describe the two releases, shared state and compatibility assumption.

## Failure sequence

List the operations, deployment steps and faults in order. Use synthetic requests.

## Acceptance checks

- [ ] Old and new versions each pass in isolation.
- [ ] A specific upgrade or rollback violates a named invariant.
- [ ] A compatibility change passes the same scenario.

# Final design handoff — revision 142
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575.
Decision: approve the design for staged implementation planning, not unconditional implementation completion or D4 certification. This handoff controls conflicting earlier proposals; upstream authoritative contracts retain precedence. No repository changes are authorized by this archive alone.

## Work packages and exit gates
| Package | Deliverable | Exit evidence | Dependency |
|---|---|---|---|
| P0 | Freeze baseline, map all 277 identified functions, 135 root reexports and public types/methods; resolve remaining caller inventory | Compiler-backed API and dependency inventory, historical fixtures | None |
| P1 | Neutral commands, queries, decisions, errors and injected ports | Unknown authorized consumer compiles without engine edits; no consumer dependencies | P0 for affected interfaces |
| P2 | Policy, temporal and recognition engine | Deterministic replay, explicit missing evidence, stable recognition identity | P1, declared upstream contracts |
| P3 | Posting intent and receipt resolution | Core validation, atomic adapter commitment, verified receipt, uncertain outcome recovery | P1–P2 |
| P4 | Treatments and perspectives, including project/product/distributed accounting | Capability-by-capability legacy equivalence or approved defect correction | P2–P3 |
| P5 | Statements, consolidation, disclosures and measures | Exact snapshot reconciliation, completeness and historical replay | P2–P4 |
| P6 | Compatibility adapters and cutover | All existing consumers compile and pass regression, migration and recovery tests | P0–P5 |
| P7 | Independent acceptance | Security, concurrency, financial integrity, resource and offline tests; signed release evidence | P6 |
P0 inventory, P1 interface design and upstream contract gap resolution may proceed in parallel. No affected implementation may bypass its exit gates. No deletion of legacy paths until migration evidence is accepted.

## Non-negotiable constraints
Safe Rust; no consumer names, allowlists, industry switches or fixed book kinds in semantic dispatch. Consumer identity is authorization/provenance evidence only. Canonical Common facts and values, approved policy and authoritative scope determine treatment. No second canonical schema, ledger, balance store, generic math, operational registry, transport or scheduler. Calculations admitted only after unique pure composition evidence. Missing upstream capability blocks affected work. Common and Calculations reconciliation uses design contracts only. No arbitrary resource limits; enforce explicit resource policy and disclose incomplete results.

## Open evidence register
- G1: 34 skipped domain files and incomplete domain search (cursor 42.2.21.5); search counts are not proof of absence of callers.
- G2: API server lib.rs and records.rs skipped; remaining pagination of seven consumer files and financial-integrity source. Three direct dependent components and nine referencing source files identified, not exhaustive.
- G3: Complete public type/method/trait/constant and alias inventory; 277 top-level functions identified by text extraction, not compiler-certified.
- G4: Resolve actual upstream declared interfaces and missing capability contracts without modifying Common or Calculations designs.
- G5: No Rust compilation, tests, migration or production verification performed. All acceptance scenarios are specifications only.
These gaps are explicit implementation entry/exit tasks, not waived findings. Final design handoff is not a claim that all reconciliation evidence is closed.

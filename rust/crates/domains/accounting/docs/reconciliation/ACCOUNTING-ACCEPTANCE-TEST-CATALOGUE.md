# Accounting acceptance test catalogue

Design-stage specifications; no executable test has been run. Fixtures use canonical upstream types only after contract resolution.

| ID | Scope | Fixture / action | Required assertion |
|---|---|---|---|
| A01 | Consumer independence | Register an unfamiliar fact producer through the public contract | No consumer-specific dispatch or dependency; supported treatment succeeds |
| A02 | Unknown treatment | Submit valid evidence with no applicable policy | Explicit unsupported or review result; no posting |
| A03 | Recognition identity | Submit invoice, fulfilment and payment evidence for one transaction concurrently | Distinct legitimate recognition stages preserved; duplicate effect rejected |
| A04 | Policy history | Change policy after a committed decision | Historical replay uses original revision; correction is linked |
| A05 | Precision | Allocate a monetary total with indivisible residual | Canonical rounding and exact conservation; no float conversion |
| A06 | Missing FX | Submit foreign currency evidence without required rate | No default rate; unresolved decision |
| A07 | Continuous statements | Query before and after period close at same committed watermark | Same financial facts; close not required for reporting |
| A08 | Temporal cutoff | Record late evidence with earlier effective date | Effective and knowledge-time queries distinguish results |
| A09 | Uncertain commit | Interrupt submission after durable commit before receipt | Lookup original operation; no second posting |
| A10 | Offline conflict | Submit incompatible intentions from disconnected devices | Provisional status explicit; authoritative conflict resolution |
| A11 | Security | Supply forged actor or expired authorization | No commit; trusted authority decides |
| A12 | Regulatory | Supply unresolved applicable jurisdiction | Indeterminate; affected operation blocked |
| A13 | Consolidation | Supply same amount with different currency and unrelated counterparties | No automatic elimination |
| A14 | Project accounting | Supply progress and costs without recognition criteria | No invented earned revenue |
| A15 | Product accounting | Supply production cost and inventory movement evidence | No second costing or stock register; policy-based treatment |
| A16 | Restricted funds | Supply restricted grant and unrelated expenditure | Restrictions preserved; no unauthorized reclassification |
| A17 | Simulation | Evaluate hypothetical transaction | No committed journal or actual balance change |
| A18 | Recovery | Restore snapshot and replay authorized committed outcomes | Identical decision provenance and no duplicate effects |
| A19 | Pagination | Query more records than legacy fixed cap | Stable scoped cursor exposes all authorized results |
| A20 | Correction | Reverse an existing committed accounting effect | Original history immutable; linked authoritative reversal |

Each test must record policy revision, evidence identity, scope, snapshot, expected outcome and actual authoritative receipt where applicable. Run deterministic fixtures locally and through supported distributed execution paths. Failure blocks the affected capability.

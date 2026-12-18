# COM-DAYCOUNT-BASIS

**Lane:** Shared value & interchange acceptance. **Status:** Proposed · **Fixture:** NotRun.

[Source design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/COMMON-DESIGN.md) · [Calculations master at the pin](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/CALCULATIONS-DESIGN.md) · [Ownership/admission matrix](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reconciliation/FORMULA-OWNERSHIP-MATRIX.md)

## Required behavior

Delegate time basis and reusable day-count to appropriate Common Calendar/Financial Mathematics owner; no independent formula in Calculations.

## Refusal and acceptance boundary

DayCountConventionMissing refuses inferred trading convention.

Use canonical Common definitions and owner-approved inputs. A matching equation, solver or data type must delegate to its authoritative owner. An unavailable canonical API is a migration blocker. A residual Calculations composition stays unapproved until distinct reuse, semantic non-duplication, owner review and consumer parity are evidenced. No operative rules, persistence, external access, authorizations, postings or regulatory filing from these fixtures. The contract does not qualify a new Common change.

## Acceptance fixture

Actual/365 and Actual/Actual over a leap-day window remain distinguishable.

Record scope, source and method edition, exact input and result (or declared approximation bounds where required), independent oracle and executed status. Report absence of supporting evidence as NotRun, not Pass.

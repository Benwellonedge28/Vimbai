# Defined benefit roll-forward

Pinned source: [rust/crates/calculations/group_accounting/src/pension.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/pension.rs). Git blob `b03543be8342abcd634ebbce9022edd702a20291`.

**Observed at the pin.** calculate rolls obligations/assets and uses expected return when actual zero; computes interest and remeasurement and nonnegative asset/liability split.

**Implementation and preservation contract.** Keep exact legacy fallback and separate qualified measured-zero case in new design.

**Acceptance and floor.** Expected30, actual0 reproduces actual30 case; surplus only asset and deficit only liability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Keep plan benefits distinct from employer payment

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b03543be8342abcd634ebbce9022edd702a20291`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Group calculation owner

**Typed input and preconditions:** Scoped valuation cut, qualified instrument/timeline and input amounts; pinned floating model for defined benefit and assets..

**Required result:** Return separate modeled movements for obligation and plan assets; preserve effective cut and declared method.

**Failure/no-effect boundary:** Never count benefit paid from plan as fresh employer payroll or actual cash without independent evidence.

**Acceptance cases (NotRun):**

- B115-15-A: Modeled plan-paid benefit adjusts specified obligation and asset components only once.
- B115-15-B: Mixed valuation cuts reject qualification; legacy model remains available with its basis.

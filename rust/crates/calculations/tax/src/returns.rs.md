# Tax return compatibility figures

Pinned source: [rust/crates/calculations/tax/src/returns.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/returns.rs). Git blob `13723bcdecf4e7f743169a19dbb7055002766b64`.

**Observed at the pin.** prepare_tax_return adjusts profit by permanent differences, separately models deferred items and uses fixed .25 rate; credits floor net at zero.

**Implementation and preservation contract.** Preserve categorized outputs, never label as current tax rate, signed return or filing.

**Acceptance and floor.** Profit100 and none adjusted gross25; credit30 gives zero modeled net; zero profit guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Mark tax preparation as unfiled

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `13723bcdecf4e7f743169a19dbb7055002766b64`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations prepares under typed policy; external reporting separately authorized

**Typed input and preconditions:** Synthetic policy and exact basis/cut; pinned flat adjustment/credit arithmetic..

**Required result:** Return Prepared/NotFiled separately from authorization/submission, preserving pinned preview under explicit version.

**Failure/no-effect boundary:** Output never files, sends or proves actual law.

**Acceptance cases (NotRun):**

- B115-17-A: Pinned legacy model reproducible without creating a filing record.
- B115-17-B: Missing appropriate production policy yields blocked qualification and no external outcome.

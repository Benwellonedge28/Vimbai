# Income statement and optional EPS

Pinned source: [rust/crates/calculations/ratios_statements/src/income_statement.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/income_statement.rs). Git blob `057e69bafc01095526e1c949adaca6924dbadff9`.

**Observed at the pin.** Total revenue includes other income but gross and margin use primary revenue and pretax excludes other; EBITDA adds back depreciation/amortization; tax base floors at zero, absent/zero shares no EPS.

**Implementation and preservation contract.** Preserve compatibility and shared rounding; not tax determination or posting.

**Acceptance and floor.** Only other income changes total, not pretax; losses tax0, zero revenue margin0, absent/zero/present share count.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Preserve EPS and margin dimensions

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `057e69bafc01095526e1c949adaca6924dbadff9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations evaluates share-based ratios; Accounting owns presented basis.

**Typed input and preconditions:** ExactNetIncome, BaseRevenue, AverageShares evidence, ShareClass, numerator currency, period, BasicOrDiluted, formula and rounding revisions.

**Required result:** Margin is exact income/revenue for nonzero revenue; EPS is exact income/applicable shares in currency/share. Distinguish NotSupplied from UndefinedZeroShares.

**Failure/no-effect boundary:** Negative count or mismatched period/class returns failure; zero denominator is not zero EPS or margin.

**Acceptance cases (NotRun):**

- B103-13-A: Income USD1 on three matching shares yields exact 1/3 USD/share and display 0.33.
- B103-13-B: Zero supplied shares is UndefinedZeroShares; omitted shares is NotSupplied.

# Ordered management-account arithmetic

Pinned source: [rust/crates/calculations/ratios_statements/src/management_accounts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/management_accounts.rs). Git blob `04bb38b9a4179d02d7ab46dfe984c485ca38bc88`.

**Observed at the pin.** Ordered pairs all contribute to totals but keyed lookup first match. COGS uses keyed and EBITDA all costs. Missing current liability zero in balance sheet but working-capital block uses1; explicit zero guarded.

**Implementation and preservation contract.** Keep missing vs explicit zero and duplicate data semantics, no certified owner balance.

**Acceptance and floor.** Assets200 and absent gives WC199 ratio200 with liability total0; explicit zero yields WC200 ratio0; duplicate COGS fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Do not fill omitted liabilities

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `04bb38b9a4179d02d7ab46dfe984c485ca38bc88`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ratios Statements aggregates mapped facts; Accounting owns mapping.

**Typed input and preconditions:** Stable SourceLineIds, typed exact lines, Currency, MapRevision and ExpectedInputKinds.

**Required result:** Sum distinct mapped lines; explicit zero liabilities yields exact working capital equal to assets and undefined current ratio. Missing liabilities returns MissingInput for both.

**Failure/no-effect boundary:** Duplicate ID with any payload blocks qualification; do not use display name or first-hit lookup as canonical identity.

**Acceptance cases (NotRun):**

- B103-18-A: Assets 200 plus explicit liabilities zero yields working capital 200; absent liabilities does not.
- B103-18-B: Two unique mapped COGS records sum, but duplicate source ID fails prior to aggregation.

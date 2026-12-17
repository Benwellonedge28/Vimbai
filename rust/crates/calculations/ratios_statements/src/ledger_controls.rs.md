# Coverage ratios and covenant samples

Pinned source: [rust/crates/calculations/ratios_statements/src/ledger_controls.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/ledger_controls.rs). Git blob `56c52007f10e830d7c31a0073b83c4589239388f`.

**Observed at the pin.** Defines suspense/fees payloads with no mutations; coverage ratios independently guarded, bands at4/2, preset covenants 2.5/1.25/.25 compare raw values.

**Implementation and preservation contract.** Preserve legacy rounding and thresholds, no actual covenant approval, suspense correction or fee posting.

**Acceptance and floor.** TIE2.499 rendered2.50 remains false; exact2/4; zero interest distinct from nonzero principal denominator.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Do not infer covenant certification

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `56c52007f10e830d7c31a0073b83c4589239388f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations supplies coverage; contractual rule authority supplies applicable version.

**Typed input and preconditions:** Aligned exact EBIT, interest, principal, debt and other rule-specific inputs with FormulaId, threshold and comparison revision.

**Required result:** Return exact per-metric ratios plus NumericalPass or NumericalFail only for applicable rules; Undefined when denominator is zero.

**Failure/no-effect boundary:** Mixed currencies or incompatible formula block assessment. No approvals, journal or contract enforcement.

**Acceptance cases (NotRun):**

- B103-16-A: Exact TIE 2.499 displays 2.50 but fails inclusive threshold 2.50; exact 2.50 passes.
- B103-16-B: EBIT 8 principal 4 interest 0 gives undefined TIE and exact DSR 2 under principal-plus-interest variant.

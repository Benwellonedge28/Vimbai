# Coverage ratios and covenant samples

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to where the same sums already were: a suspense account to [accounting/src/suspense.rs](../../../domains/accounting/src/suspense.rs.md), bank charges and the cover of interest to [reporting/src/analysis.rs](../../reporting/src/analysis.rs.md).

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


## Ledger controls compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of ledger controls. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/ledger_controls.rs`, line 6. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Defines suspense/fees payloads with no mutations; coverage ratios independently guarded, bands at4/2, preset covenants 2.5/1.25/.25 compare raw values. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Ledger controls compatibility and qualified results
   ↓
Scoped ledger controls compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: TIE2.499 rendered2.50 remains false; exact2/4; zero interest distinct from nonzero principal denominator. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.

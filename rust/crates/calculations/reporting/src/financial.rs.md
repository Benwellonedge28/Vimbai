# Financial statement projection

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The three statements with their totals. Address `financial-report-generate`.

| Rule | Where it is tested |
| --- | --- |
| The totals and the four figures follow from the lines | `the_totals_and_the_figures_follow_from_the_lines` |
| A line that was not sent is named, what needs it is null, and the report is incomplete | `a_line_that_was_not_sent_is_named` |
| Without equity there is no return on it | `a_company_that_owes_more_than_it_has_has_no_return_on_equity` |

Pinned source: [rust/crates/calculations/reporting/src/financial.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/financial.rs). Git blob `06d199b1f326636070c662c1061adffec225782b`.

**Observed at the pin.** generate_financial_report derives equity; current ratio falls back to liability1 when denominator not usable; reports statements and four metrics.

**Implementation and preservation contract.** Retain original fallbacks under compatibility. Do not treat derived residual as evidence of balanced journals or a verified statement.

**Acceptance and floor.** Missing denominator keeps legacy ratio based on assets; imbalance fixture must not qualify audit or ledger evidence solely because total shown.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Prove financial statement completeness separately from arithmetic

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `06d199b1f326636070c662c1061adffec225782b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting qualifies source evidence; Calculations derives exact figures.

**Typed input and preconditions:** Approved same-scope snapshot, stable mapped lines, Currency, ReportFormulaRevision and DeclaredCompleteness.

**Required result:** Compute exact totals, keep declared line basis and absence classification, and report derived equity separately from source equity; require explicit match or qualified reconciliation for certification.

**Failure/no-effect boundary:** Missing a required source section cannot be replaced with f64 zero; disagreement prevents qualified emission, not legacy preview.

**Acceptance cases (NotRun):**

- B104-03-A: Assets 150 liabilities 40 produces derived equity 110, yet a source equity 109 yields a reconciliation difference of 1.
- B104-03-B: Absent COGS produces NotSupplied for a required margin, not a certified 100% margin.


## Financial compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of financial. The pinned source anchor is `rust/crates/calculations/reporting/src/financial.rs`, line 13. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate_financial_report derives equity; current ratio falls back to liability1 when denominator not usable; reports statements and four metrics. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Financial compatibility and qualified results
   ↓
Scoped financial compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Missing denominator keeps legacy ratio based on assets; imbalance fixture must not qualify audit or ledger evidence solely because total shown. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.

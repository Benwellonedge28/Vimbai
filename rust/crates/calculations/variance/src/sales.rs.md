# Sales revenue vs contribution variance

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Sales against the plan, split into price, quantity and mix. Exact decimals; amounts are answered as text with two decimal places. The division comes last, so it costs no digit. Since 2026-12-27 it answers at `sales-variance-analyze` and `sales-variance-contribution`.

| Rule | Where it is tested |
| --- | --- |
| The split by income | `price_volume_mix_matches_python_service` |
| The split by what each sale leaves after its costs | `cm_volume_mix_yield_matches_python_service` |
| Long amounts keep every digit | `a_long_amount_keeps_its_cent_and_is_answered_as_text` |

Pinned source: [rust/crates/calculations/variance/src/sales.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/variance/src/sales.rs). Git blob `0eb71df2e458442a4cfc01c0d8d72393403da21c`.

**Observed at the pin.** sales_price_volume_analysis splits price, volume, mix and quantity using revised budget; sales_volume_cm_analysis uses budgeted contribution margins, yield=volume−mix.

**Implementation and preservation contract.** Preserve dimensions and both bases. Do not label contribution result as revenue or cash; no ledger effects or source facts inferred.

**Acceptance and floor.** Fixture with changed quantities and equal prices isolates volume effect; add multi-item mix, zero budget volume and contribution-versus-revenue comparison.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Batch 113 readiness rider: Distinguish sales variance convention and source proof

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0eb71df2e458442a4cfc01c0d8d72393403da21c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns numerical analysis, Reporting publishes versioned result

**Typed input and preconditions:** Exact price and quantity facts, currency/unit and matched periods, method revision; pinned legacy has revenue-based and budget contribution-based conventions..

**Required result:** Preserve each existing output and qualify exact results with declared method; return NotEvaluated for unavailable basis.

**Failure/no-effect boundary:** No margin or physical stock proof from estimated volume; no mixing conventions or autosubstituting forecast as actual.

**Acceptance cases (NotRun):**

- B113-08-A: Actual price 6 budget 5 and eligible exact quantity2 gives revenue price variance 2.
- B113-08-B: Budget contribution basis missing leaves contribution variant NotEvaluated even when price variant is valid.


## Sales compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of sales. The pinned source anchor is `rust/crates/calculations/variance/src/sales.rs`, line 18. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. sales_price_volume_analysis splits price, volume, mix and quantity using revised budget; sales_volume_cm_analysis uses budgeted contribution margins, yield=volume−mix. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Sales compatibility and qualified results
   ↓
Scoped sales compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Fixture with changed quantities and equal prices isolates volume effect; add multi-item mix, zero budget volume and contribution-versus-revenue comparison. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.

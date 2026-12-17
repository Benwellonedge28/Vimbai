# Sales revenue vs contribution variance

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

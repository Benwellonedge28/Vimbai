# Consumer migration evidence — Batch 98

Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh complete returned files: calculations/treasury_fx/src/lib.rs (2fb690a8709349a85b7c183dec631719e8a5a68e), kernel/ledger-core/Cargo.toml (eabaaa41ba14f10beef819f654a9e4c51fde949e), adapters/wire/Cargo.toml (11294fc89389081140190e2c94ea960ca08fa23a), relative to rust/crates/. No builds or source changes.

## Consumer migration contracts
| Consumer | Observed evidence | Proposed migration | Admission evidence |
|---|---|---|---|
| Treasury FX | Reexports Money and five normal/option functions | Preserve export identity; delegate probability to Statistics and pricing to Valuation through compatible facade | Compile existing imports; compare textbook call, put-call parity, expiry, zero volatility and extreme tails |
| Ledger Core | Direct Common path dependency; lib and cdylib targets | Preserve Money identity and canonical financial bytes; no reverse dependency or ledger changes in Common scope | Both target builds; independent replay/hash and historical fixtures; separate kernel approval |
| Wire | Direct Common and BigDecimal dependencies; 13 other internal dependencies | Inspect endpoint decoding individually; one canonical Money representation; retain legacy schema with explicit versioned conversion | Exact decimal roundtrip, missing/null distinction, malformed input rejection, old/new schema differential tests |

Treasury FX also exports its own Currency, ExchangeRate and RateBook names from fx_rates. Names alone do not prove duplicate semantics; inspect definitions before migration. Preserve translation policy and approved posting rates in owning components. Wire manifest establishes dependencies, not actual endpoint behavior. Ledger Core manifest establishes dependency direction, not actual symbol usage.

## Migration sequence
1. Inventory actual imports and reexports across all workspace targets, including indirect callers. Record symbol, consumer path, feature and historical schema.
2. Freeze canonical type identity and existing valid behavior. Classify deliberate correctness changes separately from compatibility regressions.
3. Add checked interfaces alongside legacy entry points. Reject invalid values explicitly; do not silently change persisted data or reinterpret historical bytes.
4. Differentially verify each consumer using exact monetary fixtures, missing data, nonfinite values, precision boundaries, signed allocation and resource exhaustion. Require deterministic replay where promised.
5. Migrate in isolated cohorts with rollback to compatible code and preserved historical evidence. Do not roll back committed financial records by rewriting them.
6. Retire legacy exports only after complete usage inventory, supported target builds, conformance and independent approval. No date-based automatic retirement.

## Acceptance cases (proposed, not executed)
- Money string 9007199254740993.123456 survives wire roundtrip exactly; numeric legacy input must not silently claim exactness.
- Missing, null and explicit zero are distinguishable according to versioned schema.
- Allocation of 2 among three equal weights at scale zero terminates and sums to 2; negative counterpart sums to -2.
- Existing Treasury FX Money reexport remains the same Rust type, not a wrapper or competing decimal implementation.
- Standard normal survival at 10 remains positive with declared relative error; option expiry and zero volatility have explicit semantics.
- Ledger canonical bytes and historical hash verification remain unchanged for valid historical records; independent kernel qualification required before deployment.
- A failed migration cohort does not publish partial authoritative financial results.

All sixteen specialist foundations remain subject to consumer inventory. No new dependency edges admitted; 187 incomplete contracts retain status. No source changes, no executable tests, no D4 promotion.


## Batch 119 — Consumer migration qualification

See `assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` relative to Common root. Nine evidence-labelled consumer cohorts; fresh document_money source confirms lossy numeric rate decoding and malformed-as-absent behaviour. Require exact lexeme, qualified currency pair, historical schema, read-only shadow comparison, explicit cutover and rollback without rewriting commitments. 604 reference assertions passed; no Rust or consumer cutover qualification. Existing registers and Ledger Core unchanged.

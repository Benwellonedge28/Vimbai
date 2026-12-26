# Financial semantics and shared calculation qualification — Batch 54

Status: proposed design; no implementation or D4 claim. Source snapshot: a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Evidence

- `rust/crates/common/src/document_money.rs`: blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`.
- `rust/crates/common/src/normal.rs`: blob `659c69aa78b9b26481d995fbf38203db360ca914`.
- `rust/crates/common/src/ledger.rs`: blob `59a910da33250918945d6c4d50e9ce5c8f9facb4`.

## Qualification contracts

### FS-01 — `document_money::exchange_rate`

Observed: Numeric values pass through as_f64.

Target: Parse original decimal lexeme or require decimal string; reject unsupported precision.

Acceptance: 9007199254740993 and fractional rates round-trip exactly; no float intermediate.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-02 — `document_money::exchange_rate`

Observed: Unsupported types and empty strings collapse to absence.

Target: Typed Missing/Invalid/Valid; only explicitly permitted absence triggers policy resolution.

Acceptance: Boolean, object, array and malformed string rejected; null policy tested.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-03 — `document_money::named_currency`

Observed: Non-string becomes empty; uppercase alone is not validation.

Target: Resolve against versioned currency registry; retain original evidence.

Acceptance: Unknown and retired codes tested at effective date; missing differs from invalid.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-04 — `normal::d1_d2 and Black-Scholes`

Observed: Unchecked logarithm and division domains.

Target: Validate finite positive spot/strike, nonnegative time/volatility; define expiry and zero-volatility limits.

Acceptance: Expiry intrinsic value, zero-volatility discounted payoff, invalid input errors, parity.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-05 — `normal::norm_cdf`

Observed: Complement cancellation and asymptotic approximation.

Target: Statistics owns stable CDF/survival functions and declared accuracy envelope.

Acceptance: Compare independent high precision vectors around branch boundary and extreme tails; monotonicity and symmetry.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-06 — `normal::payload_text`

Observed: Unrelated JSON helper defaults missing/wrong type to empty.

Target: Wire owns transport extraction; typed consumers receive validated fields; compatibility facade until callers migrate.

Acceptance: Missing, empty, wrong type and valid values distinguishable in strict API; old API parity.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-07 — `ledger::replayed_balances`

Observed: Invalid amount becomes zero; numeric amount passes through float.

Target: Typed exact amount; return explicit error with record identity; quarantine only via domain policy.

Acceptance: Malformed and large amounts cannot silently alter balances; no partial authoritative result.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-08 — `ledger::replayed_balances`

Observed: Missing party becomes empty key.

Target: Require validated book-scoped party identity at domain boundary.

Acceptance: Missing/empty and cross-book identities rejected; distinct parties never merge.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-09 — `ledger::replayed_balances`

Observed: Linear search for each entry gives quadratic worst case.

Target: Indexed aggregation with explicit first-seen order; bounded resource policy supplied by caller.

Acceptance: Reference parity, deterministic order, high-cardinality scaling and cancellation tests.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

### FS-10 — `ledger::replayed_balances`

Observed: Caller closure determines movement; unknown may map to zero.

Target: Versioned domain movement policy with explicit unknown versus intentional no-op; record policy version.

Acceptance: Unknown type fails strict replay; memo no-op retained; historical policy replay stable.

Evidence gate: source review, executable consumer regression and independent reference comparison; pending.

## Ownership and migration

Statistics owns probability primitives; Financial Math owns generic pricing mathematics subject to reconciliation with existing calculation packages; Valuation owns instrument-specific model selection. Wire owns transport parsing; Common retains exact monetary and currency primitives. Receivables and Payables own movement semantics. Common aggregation is not authoritative ledger replay; Ledger Core retains journal integrity and Ledger Services orchestration. No reverse dependency from Common into domains, wire or kernel. Keep old symbols as compatibility facades until call sites are inventoried and qualified; do not move JSON parsing into a dependency that creates a cycle. Strict interfaces may coexist with legacy interfaces, but authoritative paths must use strict validation. Never rewrite historical records to satisfy new validation; retain original bytes and report exceptions.

## Sequencing and rollback

Inventory actual imports and classify authoritative versus approximate consumers. Introduce typed strict interfaces and independent fixtures. Compare valid legacy outputs and explicitly classify invalid-input differences. Migrate wire and domain callers independently, with shadow comparison on read-only data. Require exact monetary reconciliation and unchanged historical ledger hashes before retiring legacy helpers. Roll back consumer routing if discrepancies arise; preserve original records and versioned policies. Numerical model changes require documented error envelopes, version identifiers and independent vectors; no bitwise cross-platform promise for unqualified floating-point calculations.

## Traceability

FS-01–10 are supplemental source contracts, not replacements for OVL-001–300, CO-01–20, DA-01–36 or FC-001–487. Exact per-finding mapping and complete call-site inventory remain pending. No source changes or tests executed.

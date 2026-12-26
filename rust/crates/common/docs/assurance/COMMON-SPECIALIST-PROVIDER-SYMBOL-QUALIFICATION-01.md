# Batch 222 — Specialist provider symbol qualification, tranche 1

Baseline: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Four complete pinned source files read. Existing FC-440–487 and 126 prerequisite routes remain controlling; no new contract IDs or graph edges. Candidate consumer routes are not verified call sites. Common architecture frozen; Accounting independently reconciled; Ledger Core unchanged.

## Source evidence and admission conditions

| Source / blob SHA | Observed symbols | Existing behavior | Required qualification before admission |
|---|---|---|---|
| `src/clock.rs` / `7d656493ea94c194df5e14d12ef5bfac27a9383e` | `moment` | SystemTime epoch seconds as f64; pre-epoch error becomes zero | Preserve legacy observation format; deterministic calendar/event computations consume explicit time; distinguish clock failure from actual epoch; test rollback, pre-epoch and replay. Existing monotonicity test is not proof of monotonic wall clock. |
| `src/numbers.rs` / `527a3822d8574b88cd0b90a815371336839bcd29` | `round_dp`, `money`, `python_float` | Float formatting and parsing; money rounds to two places; nonfinite values pass through | Preserve Python parity only at legacy boundary; exact Money remains authoritative; specialist unit/statistics/math callers must declare numerical representation and error policy; test nonfinite inputs, ties, currency precision and large requested precision under resource policy. |
| `src/ids.rs` / `15163aa4bfbf170f18c5845733a2be5b1c3f4512` | `service_id` | Clock nanoseconds XOR process-local atomic counter, UUID-shaped string | Preserve existing IDs; no cryptographic randomness or distributed uniqueness claim; distinguish reference IDs from security tokens and operation identity; test concurrent generation, restart, clock rollback and cross-process collision handling. |
| `src/document_money.rs` / `fabb46fc940676e3b61a220314d82361ecbcc5a0` | `exchange_rate`, `named_currency` | Missing/null/empty rate yields None; JSON number goes through as_f64; unsupported type can become empty; positive parsed Money required; currency trimmed and uppercased | Distinguish absent from malformed; qualify exact decimal wire conversion and explicit currency reference resolution; preserve legacy behavior only through named compatibility boundary; test boolean/object, null, zero, negative, high precision, unknown currency and historical reference versions. |

## Candidate specialist reuse and limits

Calendar and economic events may consume explicit observation evidence, not infer event order from wall clock. Financial mathematics, units, actuarial and statistics may use qualified numerical helpers but must not inherit two-decimal monetary policy. Contracts, classification, jurisdiction, standards, commodities and economic events may consume scoped identifiers but must not infer uniqueness or authority from UUID shape. Currency, valuation, market data and internationalisation may consume document currency/rate evidence without treating a document assertion as a verified market quote. Financial instruments may consume exact amounts and explicit rate evidence without owning monetary primitives. These are design constraints, not verified consumer call sites.

## Admission status

Four provider files inspected in this tranche; remaining provider symbol inspection and repository-wide consumer discovery open. Bulk reads initially exceeded connector output budget; reduced request to four complete files. No Rust tests executed; no source changes, dependency changes, gate closure or D4 certification. Existing architecture and prior acceptance criteria preserved. Next tranche: remaining numerical, currency, date and ledger/hash providers, then actual consumer call-site qualification.

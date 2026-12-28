# Batch 108 — Instrument, contract and occurrence interface closure

## Evidence and limitations
Fresh complete inspection of `rust/crates/common/src/ledger.rs` at commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `59a910da33250918945d6c4d50e9ce5c8f9facb4`. `amount` converts JSON numbers via f64; `replayed_balances` substitutes zero for absent/invalid amounts and empty strings for absent party/type. Caller controls movement; unknown types can become no movement. Linear party lookup implies worst-case quadratic work; output preserves first appearance. This is a legacy projection helper, not proof of authoritative ledger behavior. Existing Money arithmetic should be preserved. No Rust tests executed.

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.

## Individual contract dispositions (proposed, not implemented)
| FC | Registered path | Requirement |
|---|---|---|
| FC-271 | `src/contracts/evidence/validation.rs` | Validate evidence shape and revision references; authenticity remains Security authority. |
| FC-273 | `src/contracts/identity/revisions.rs` | Immutable amendment identity; reject conflicting content under same revision; retain effective and recorded times. |
| FC-275 | `src/contracts/terms/consideration.rs` | Typed signed consideration with currency or quantity; missing is not zero. |
| FC-276 | `src/contracts/terms/contingencies.rs` | Three-valued condition evaluation; unknown cannot imply fulfilled. |
| FC-278 | `src/contracts/terms/rights.rs` | Represent rights and obligations independently of accounting recognition. |
| FC-279 | `src/contracts/terms/schedules.rs` | Use Calendar schedules; distinguish due date from actual settlement. |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | Return classification evidence, not accounting classification decisions. |
| FC-283 | `src/financial_instruments/history/revisions.rs` | Retain immutable instrument revisions and historical lookup. |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Namespace instrument identity; ticker is an alias, not identity. |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Generate contractual cash-flow terms; actual cash flows require occurrence evidence. |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Represent contingent payoff conditions; unresolved inputs remain unresolved. |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Debt terms distinguish principal, coupon, maturity and fixing evidence. |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Typed derivative payoff terms; delegate numerical pricing to Valuation. |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Equity rights and distribution terms; no ownership register. |
| FC-295 | `src/economic_events/effects/references.rs` | Reference effects without committing postings or duplicating Ledger Core. |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Preserve source and revision evidence; digest is not authorization. |
| FC-299 | `src/economic_events/facts/resources.rs` | Typed resource facts; distinguish missing, zero and nonmonetary. |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Separate occurrence identity from operation idempotency; conflict on changed canonical content. |
| FC-303 | `src/economic_events/relationships/causality.rs` | Distinguish causal evidence from correlation; reject cycles in declared strict causal graph. |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Versioned occurrence taxonomy; unknown kind is not a zero movement. |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Separate occurrence, effective and recorded time; preserve historical cutoff. |

## Acceptance and reference verification
Executed 5150 exact rational conservation checks for integral obligations 1–100 and settlements 0–obligation inclusive. Each verifies outstanding + settled = original. This is an arithmetic reference identity only, not a test of contract state transitions or Rust. Proposed additional acceptance: overperformance must follow explicit policy; missing consideration is unavailable; same ID/different content conflicts; same amount/different occurrence IDs remain distinct; missing fixing is unavailable; perpetual maturity distinct from missing maturity; unknown contingency stays unknown; late correction excluded from original cutoff; causal cycle rejected; unauthorized evidence rejected even with valid digest; offline missing revision unavailable; exhaustion cannot commit. No new dependency edges or readiness promotion. Preserve all original registers and 187 incomplete prerequisite contracts pending evidence.

# Batch 150 — Shared error and resource contract decisions

Archive-based refinement of RFM-01–08 and Batch 136/137/147/149. No fresh source or Rust execution. All decisions proposed.

| FC | Canonical path | Binding |
|---|---|---|
| FC-046 | `src/errors/arithmetic.rs` | Undefined arithmetic, domain and convergence causes; distinguish mathematical unresolved outcome from failure. |
| FC-047 | `src/errors/compatibility.rs` | Unsupported semantic edition and legacy mapping; no downgrade. |
| FC-048 | `src/errors/conversion.rs` | Lossy conversion, incompatible dimensions or range; preserve cause. |
| FC-049 | `src/errors/representation.rs` | Malformed encoding and invalid representation; no payload in public diagnostics. |
| FC-050 | `src/errors/resource.rs` | Exhaustion, cancellation and checked counter overflow; distinct stable codes. |
| FC-051 | `src/errors/temporal.rs` | Clock failure, invalid civil time and unresolved temporal evidence. |
| FC-052 | `src/errors/validation.rs` | Missing required value, invalid identity and ambiguity; specialist context wraps cause. |
| FC-102 | `src/validation/resource_budget.rs` | Single WorkBudget owner; checked reservation and accounting, no scheduling. |
| FC-120 | `src/errors/mod.rs` | Assembly and selective exports only; no second error taxonomy. |
| FC-436 | `tests/resource_limits/cases.rs` | Independent tests for reservation, cancellation, overflow and failure atomicity. |

## Budget state and transitions

WorkBudget (FC-102) owns remaining work, reserved work, live bytes and peak bytes; input/output/precision limits are separate caller policies. Work is cumulative, not refundable after execution. Memory reservations are released only after the corresponding storage is released. A child reservation deducts capacity before dispatch; on join only unused work returns. No double release, checked counters, no hidden global state. Reserve before allocation; reject if estimate cannot be represented. Runtime owns dispatch and actual process limits. Common cannot guarantee recovery from allocator abort. Cancellation is checked at explicit algorithm boundaries; a cancelled operation cannot publish a completed result. Mutable accumulators stage changes before publication. Error precedence proposal: validate structural inputs, check cancellation, reserve resources, execute and validate result; preserve primary failure and safe secondary context. No automatic retry.

## Reference verification

A finite Python integer model checks reservation and join conservation for parent capacities 0..20, child reservations 0..capacity and actual use 0..reservation. A second model checks refusal of over-reservation for requests capacity+1..capacity+5. This is not a Rust implementation or concurrency test.

Executed 1771 reservation/join cases and 105 over-reservation predicate checks; all passed. The latter checks only the rejection condition, not a real allocator.

## Acceptance obligations (unexecuted)

Test nested child budgets, concurrent reservation races, double join rejection, checked overflow, peak memory, cancellation before/after work, staged update rollback, malformed exponent expansion, diagnostic redaction and specialist causal mapping. Exact arithmetic and historical bytes must survive unchanged. Distinguish optional absence from invalid input, convergence from exhaustion, local candidate from certified optimum. No new FC IDs or edges; all seven gates remain open. Fifteen numerical extension candidates remain conditional.

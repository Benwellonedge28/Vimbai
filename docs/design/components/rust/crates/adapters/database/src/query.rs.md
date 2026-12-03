# query.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/query.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `9fed6c8c72c082522199ad541cecad4e81983eda`. Full source inspected. Authority: database crate and comprehensive design; proposed interfaces require consumer reconciliation.

## Ownership and observed implementation
Own query-value decoding, not SQL construction or authorization. `query_number` accepts integer or trimmed text and defaults on invalid input; `query_page` clamps to 0..most and casts to usize (negative most panics); `query_flag` accepts any nonzero integer, true/false/yes/no/1/0 text; invalid and absent collapse to None. `query_text` accepts nonempty strings and numbers. Existing tests explicitly expect fallback and clamping.
## Proposed interface and algorithm
`QueryField<T> { Missing, Present(T) }`; `decode_integer(input: &QueryInput, field: &FieldSpec) -> Result<QueryField<i64>, QueryFault>`; analogous boolean/text decoders; `decode_page(input: &QueryInput, budget: &ValidatedPageBudget) -> Result<PageRequest, QueryFault>`. Proposed types; no authority granted by parsing. Preserve duplicate parameters at transport boundary until schema validates multiplicity; reject duplicates for scalar fields. Reject wrong JSON shape, fractional/overflow integer, invalid boolean and forbidden text. Apply defaults only to Missing. Define boolean profile explicitly per version; strict profile accepts bool and exact true/false/1/0; legacy yes/no only via documented adapter. Validate page budget at construction: positive max, default within max, checked conversion to usize. Reject out-of-range requests with stable code, or explicitly negotiated clamping with effective limit in response. Cursor binds scope, filter digest, ordering and snapshot revision; validate through pagination authority, not this module. A zero page is only allowed if explicitly specified by endpoint contract. Reject malformed financial filters rather than widening query.
## Integration and resilience
Depends on API query schema, pagination, configuration and diagnostic authority; consumers domain list/filter handlers (inventory pending). Bound input bytes, field count and parse work before allocation; no arbitrary total record ceiling. Never echo secret filter values. Authorization must run separately; query parsing cannot grant scope. Keep old helpers for audited nonsensitive callers until migration; replace security-sensitive consumers first. Safe Rust, deterministic errors ordered by field declaration. No network dependency.
## Acceptance criteria
1. Missing integer uses declared default; invalid integer errors.
2. Overflow and fractional inputs reject.
3. Duplicate scalar fields reject before JSON collapse.
4. Negative maximum cannot construct budget.
5. Page conversion checked on 32-bit and 64-bit targets.
6. Invalid flag differs from absent flag.
7. Strict profile rejects numeric 2 as boolean.
8. Malformed filter cannot widen financial query.
9. Oversized input fails within configured budget.
10. Cursor cannot be reused across scope or filter revision.

## Freeze gate
Resolve actual callers, canonical types, nested instructions and backend conformance; execute acceptance tests and approve exact digest before D4/D5.

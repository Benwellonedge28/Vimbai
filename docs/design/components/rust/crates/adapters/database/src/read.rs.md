# read.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/read.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `5c66b3c731a7f6bb6ea3dce14f131a2f9f9c286e`. Full source inspected. Proposed interfaces require consumer reconciliation.

Own shared payload extraction, not authorization or database queries. Existing flag defaults false, maybe_flag conflates wrong type and absence, required accepts empty string, key_under chooses first non-null alias, whole casts u64 to u32, number accepts floating strings including nonfinite values, amounts substitutes zero for invalid elements, decimal returns unvalidated text. text delegates common::normal::payload_text. Preserve legacy helpers only for explicitly compatible non-authoritative callers.

Proposed FieldState<T> = Missing | Null | Present(T); read_field<T>(payload: &ValidatedObject, field: &FieldSpec<T>, budget: &ReadBudget) -> Result<FieldState<T>, FieldFault>. Schema declares allowed aliases, type, nullability, normalization, default and sensitivity. Resolve all supplied aliases; reject conflicting values, accept identical canonical values only when schema allows. Validate object and duplicate keys at decode boundary. Use checked integer conversion; distinguish malformed from overflow; reject nonfinite approximations. IDs remain strings with leading zeros; never coerce booleans to identity. Required text validates nonblank under field policy without changing meaningful content. Optional filters reject malformed input rather than widening results. Financial amounts delegate amounts.rs with original lexemes; array conversion is all-or-nothing, reports failing index, enforces byte/item/work budgets and avoids cloning entire input. Exact decimal rates use common numeric authority. Sync cursors use checked integral types, not f64.

Errors carry stable code and schema field path, not raw secrets. Stored corruption differs from client invalidity; do not authorize from defaulted flags. Integrate query.rs, common normalization, domain schemas and API decoding; audit all callers before removing compatibility functions. No implicit database mutation. Safe Rust; configurable limits and deterministic errors.

Acceptance criteria:
1. u32 overflow rejects rather than wraps.
2. Missing, null and invalid boolean differ.
3. Conflicting aliases reject.
4. Leading-zero identifier survives.
5. Nonfinite numeric input rejects.
6. Invalid amount array element fails whole array.
7. Malformed filter never broadens result.
8. Cursor above f64 exact range remains exact.
9. Budget failure returns no partial values.
10. Diagnostics identify field/index without exposing secrets.

Freeze gate: resolve canonical types, nested instructions and actual consumers; verify acceptance criteria and approve exact digest before freeze.

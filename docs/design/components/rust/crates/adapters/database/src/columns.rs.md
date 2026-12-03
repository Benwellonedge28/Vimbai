# columns.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/columns.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `fb56c3218a16ca95da14c46f1cf0ce67fc957ef3`. Full source inspected. Authority: database crate and comprehensive design; proposed interfaces require consumer reconciliation.

## Ownership and observed implementation
Own shared indexed projection and property validation for SQL adapters. `indexed` returns optional book_id/user_id/created_at strings, silently treating wrong types as absent. `unquote` parses JSON; `id_of` requires string but permits empty. `now_seq` uses wall-clock microseconds cast to i64, returning zero before epoch; not a monotonic sequence. `checked_property` accepts nonempty ASCII alphanumeric/underscore names, not schema authorization.
## Proposed interface and algorithm
`project(record: &ValidatedRecord, schema: &RecordSchema) -> Result<IndexedProjection, ProjectionFault>`; `decode_stored(raw: &[u8], expected: &IndexedProjection, schema: &RecordSchema, budget: &DecodeBudget) -> Result<ValidatedRecord, ProjectionFault>`; `resolve_property(schema: &RecordSchema, requested: &str, access: &VerifiedAccess) -> Result<QueryableProperty, ProjectionFault>`. Proposed opaque property token maps to trusted backend expression; values parameterized. Validate ownership variant Personal/Book/Platform, required IDs and canonical encoding; reject missing or conflicting protected fields. Derive indexes exclusively from validated record, compare on read, quarantine mismatch rather than repair silently. Strict JSON object, duplicate rejection and bounded decode. Allocate durable per-scope sequence in same transaction as mutation using checked increment or backend equivalent; wall time separate metadata, never ordering authority. Sequence exhaustion returns typed error; restore maintains watermark or advances fenced generation. Stable pagination key includes generation, sequence and record ID; cross-scope cursor rejected. Do not infer global order across disconnected replicas.
## Integration and resilience
Depends on canonical record schema, Graph transaction contract, verified authorization and trusted clock. Consumed by SQLite/PostgreSQL (full call-site audit pending). Schema registry owns allowed fields and visibility; this module only resolves them. Errors InvalidRecord, CorruptRecord, ScopeMismatch, ForbiddenProperty, SequenceExhausted, BudgetExceeded; public errors sanitized, protected audit references record digest. Migration scans indexed/payload discrepancies, preserves original evidence, requires explicit reconciliation before enabling writes. Safe Rust; no fixed record-count ceiling; configured decoding and scan budgets with resumable checkpoints.
## Acceptance criteria
1. Wrong-type scope field is rejected, not absent.
2. Empty ID rejected.
3. Indexed scope mismatch quarantines record.
4. Duplicate JSON keys reject.
5. Syntactically valid but unregistered property rejects.
6. Restricted property cannot be queried without authorization.
7. Concurrent committed writes receive distinct sequence keys.
8. Clock rollback does not regress sequence.
9. Restore cannot reuse committed sequence identity.
10. SQLite and PostgreSQL project identical canonical records.

## Freeze gate
Resolve actual callers, canonical types, nested instructions and backend conformance; execute acceptance tests and approve exact digest before D4/D5.

# Ownership

This file owns the dataset quarantined contract for Reference Data `events`. The planned target `src/events/dataset_quarantined.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 1934.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. For dataset quarantined, link the events record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Emit a dataset quarantine observation only for the qualified owner decision, preserving exact dataset scope and reason; quarantine is not disposal or withdrawal.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
dataset quarantined
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible dataset quarantined work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): On synthetic R2 digest/format validation failure, receive the quarantine decision and emit one scoped event. Do not announce R1 withdrawal or erase R2 staging evidence.

Original acceptance context: Apply [R07](../../REFERENCE-DATA-ACCEPTANCE-170.md#r07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

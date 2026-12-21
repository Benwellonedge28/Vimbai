# Ownership

This file owns the qif contract for Multimodal `interoperability/financial`. The planned target `src/interoperability/financial/qif.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 2109.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. For qif, bind the interoperability / financial record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

A missing account label remains unresolved and is never replaced with a guessed account.

# Integration

```text
authorized audience and redacted capture projection
   ↓
qif
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible qif work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An observed QIF line with no account name stays unassigned even when another line matches its amount.

Apply [M05](../../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

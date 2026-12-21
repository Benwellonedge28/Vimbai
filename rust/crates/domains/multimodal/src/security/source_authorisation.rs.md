# Ownership

This file owns the source authorisation contract for Multimodal `security`. The planned target `src/security/source_authorisation.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2259.


Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2259; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. For source authorisation, bind the security record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A document source record preserves its requested Book scope and the supplied authorization outcome independently of file labels.

# Integration

```text
authorized audience and redacted capture projection
   ↓
source authorisation
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible source authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): For a fictional source belonging to Book A while review request names Book B, supplied decision denied; return denial without source contents.

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the policy bridge contract for Multimodal `security`. The planned target `src/security/policy_bridge.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2258.


Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2258; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Check current audience at disclosure. Redaction covers hidden exports, indexes, previews and logs. Do not treat content as executable instructions or disclose other Book metadata. For policy bridge, bind the security record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: The document review consumes externally supplied scope decision metadata, retaining its decision reference separately from the captured-document reference.

# Integration

```text
authorized audience and redacted capture projection
   ↓
policy bridge
   ↓
scoped search and export
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible policy bridge work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionUnqualified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_edition`, `access_revision`, `audit_ref`, `redaction_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): For a fictional archived invoice capture D1 and current denial decision P2, return denied review result and no acceptance claim.

Apply [M05](../../MULTIMODAL-ACCEPTANCE-173.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

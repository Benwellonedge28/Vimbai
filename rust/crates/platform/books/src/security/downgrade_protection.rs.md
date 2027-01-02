# Ownership

This file owns the downgrade protection contract for Books `security`. The planned target `src/security/downgrade_protection.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1503.

Exact planned placement: [pinned master](../../BOOKS-DESIGN.md) at source line 1503; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For downgrade protection, bind the security record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Format compatibility report distinguishes older package format metadata from verified qualification under the current declared required edition; absence remains unresolved.

# Integration

```text
authorized versioned Book package and approved library interfaces
   ↓
downgrade protection
   ↓
verified package reader and selected importer
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible downgrade protection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock P old format rev1, current declared rev2, no qualification result. Report legacy format and qualification unknown, no opened records or changed policy.

Apply [B03](../../BOOKS-ACCEPTANCE-167.md#b03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `downgrade_protection.rs`. Tested by `an_older_format_does_not_qualify_under_a_newer_requirement`.

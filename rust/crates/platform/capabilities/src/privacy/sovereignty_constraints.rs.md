# Ownership

This file owns the sovereignty constraints contract for Capabilities `privacy`. The planned target `src/privacy/sovereignty_constraints.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2104.


Exact planned placement: [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2104; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For sovereignty constraints, pin the privacy record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Record-scope descriptors preserve declared local custody boundary independently from observed data location; unknown location is not evidence of conformity.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
sovereignty constraints
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible sovereignty constraints work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Catalogue copy has local custody requirement and no current location evidence. Report required local and observed unknown, without asserting compliant storage.

Apply [C05](../../CAPABILITIES-ACCEPTANCE-168.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

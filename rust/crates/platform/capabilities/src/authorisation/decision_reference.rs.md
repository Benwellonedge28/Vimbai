# Ownership

This file owns the decision reference contract for Capabilities `authorisation`. The planned target `src/authorisation/decision_reference.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1563.


Exact planned placement: [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1563; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For decision reference, pin the authorisation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Decision reference identifies owner-produced decision revision and exact record category, independently from catalogue descriptor revision.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
decision reference
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible decision reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Capability C descriptor revision 7 and independent decision revision 2 for record category A remain separate; denied B does not inherit approval.

Apply [C05](../../CAPABILITIES-ACCEPTANCE-168.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

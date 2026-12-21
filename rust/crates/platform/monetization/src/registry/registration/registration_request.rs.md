# Ownership

This file owns the registration request contract for Monetization `registry/registration`. The planned target `src/registry/registration/registration_request.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 334.


Exact planned placement: [pinned master](../../../MONETIZATION-DESIGN.md) at source line 334; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. For registration request, pin the registry / registration record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Registration request records identify the proposed plan descriptor and its effective edition independently of any active published plan; a submitted request cannot qualify a new offering.

# Integration

```text
approved Book profile and plan catalogue
   ↓
registration request
   ↓
book-scoped commercial choice and Capabilities
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible registration request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture currently published plan P revision 2 and registration request R for P revision 3; show R pending with revision 3 and retain revision 2 as published.

Apply [M01](../../../MONETIZATION-ACCEPTANCE-168.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

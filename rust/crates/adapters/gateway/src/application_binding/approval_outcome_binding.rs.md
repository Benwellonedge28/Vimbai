# Ownership

This file owns the approval outcome binding contract for Gateway `application_binding`. The planned target `src/application_binding/approval_outcome_binding.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2416.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2416; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For approval outcome binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

Reconciliation rule: Historical approval outcome reference identifies the original owner decision and scope; an approval requirement or pending state cannot be relabelled as completed approval.

# Integration

```text
approved typed owner request and audience policy
   ↓
approval outcome binding
   ↓
scoped recipient and qualified domain service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible approval outcome binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic request Q cites pending approval P but no owner decision receipt; administrative display remains approval pending.

Apply [G05](../../GATEWAY-ACCEPTANCE-174.md#g05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the addressing / matching module surface contract for Gateway `addressing/matching`. The planned target `src/addressing/matching/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 699.

Exact planned location: [pinned master](../../../RUST-GATEWAY-DESIGN.md) line 699; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `exact_match.rs`, `longest_prefix_match.rs`, `method_match.rs`, `mount_match.rs`, `segment_match.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: The address matching metadata surface records which declared method and route revision a historical matching observation describes. Exact direct child contracts: `exact_match.rs`, `longest_prefix_match.rs`, `method_match.rs`, `mount_match.rs`, `segment_match.rs`.

# Integration

```text
approved route catalogue and qualified profile evidence
   ↓
addressing / matching module surface
   ↓
gateway route resolution and owning service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible addressing / matching module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic observations have the same path but different methods and route revisions; maintain separate matching identities, no handler invocation claimed.

Apply [G01](../../../GATEWAY-ACCEPTANCE-174.md#g01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the request consistency contract for Gateway `requests/validation`. The planned target `src/requests/validation/request_consistency.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 869.

Exact planned location: [pinned master](../../../RUST-GATEWAY-DESIGN.md) line 869; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For request consistency, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

Reconciliation rule: A historical request consistency observation binds the recorded request edition and remains distinct from owner effect.

# Integration

```text
typed authorized request and registered response schema
   ↓
request consistency
   ↓
approved consumer and owner handlers
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible request consistency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two observations share request ID but different editions; preserve independent assessment results without overwriting either.

Apply [G03](../../../GATEWAY-ACCEPTANCE-174.md#g03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

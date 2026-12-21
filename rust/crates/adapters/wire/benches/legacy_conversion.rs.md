# Ownership

This file owns the legacy conversion contract for Wire `benches`. The planned target `benches/legacy_conversion.rs` appears in the [pinned master](../WIRE-DESIGN.md) at source line 3274.

Exact planned placement: [pinned master](../WIRE-DESIGN.md) at source line 3274; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. Use isolated synthetic legacy conversion fixtures and compare exact typed values, scope and completeness. Malformed fixtures check defensive rejection only; never call real providers or exercise a live target.

Reconciliation rule: Legacy conversion benchmark reports lossless and unsupported conversion outcomes separately from duration.

# Integration

```text
versioned owner facts and isolated fixture inputs
   ↓
legacy conversion
   ↓
registered interoperable and scoped consumers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible legacy conversion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Use one synthetic legacy record with a supported label and one unmapped label; verify exact supported conversion and unsupported state for second.

Apply [W06](../WIRE-ACCEPTANCE-173.md#w06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

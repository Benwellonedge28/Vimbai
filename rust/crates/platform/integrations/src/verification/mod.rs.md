# Ownership

This file owns the verification module surface contract for Integrations `verification`. The planned target `src/verification/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2215.

Exact repository placement verified against pinned master line 2215; planned design only, not implementation evidence.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Expose the mapped local interfaces: `certification_evidence.rs`, `compatibility_verification.rs`, `connector_conformance.rs`, `interoperability_verification.rs`, `protocol_conformance.rs`, `receipt_verification.rs`, `recovery_verification.rs`, `schema_conformance.rs`, `transformation_conformance.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Expose conformance evidence bound to exact connector and schema editions; report unknown if coverage partial. Direct verified child set: connector_conformance.rs, protocol_conformance.rs, schema_conformance.rs, transformation_conformance.rs, interoperability_verification.rs, receipt_verification.rs, recovery_verification.rs, compatibility_verification.rs, certification_evidence.rs.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
verification module surface
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A connector conformance fixture covers schema 1 but runtime descriptor points schema 2; schema 2 remains unqualified.

Apply [I06](../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

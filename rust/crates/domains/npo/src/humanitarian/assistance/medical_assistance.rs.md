# Ownership

This file owns the medical assistance contract for Npo `humanitarian/assistance`. The planned target `src/humanitarian/assistance/medical_assistance.rs` appears in the [pinned master](../../../NPO-DESIGN.md) at source line 1252.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1252](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1252).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. For medical assistance, pin the humanitarian / assistance record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

**File-specific invariant:** File-specific design boundary preserves opaque assistance record and supplied review/delivery reference metadata only, no medical advice, clinical data or award. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
approved programme scope and consented operational evidence
   ↓
medical assistance
   ↓
programme evaluation and safeguarding review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible medical assistance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `EligibilityUnverified`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_revision`, `participant_ref`, `consent_scope`, `service_record_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N04](../../../NPO-ACCEPTANCE-165.md#n04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fictional assistance descriptors share programme label but distinct case IDs, one lacking delivery pointer. Reader records documentary coverage without exposing health information.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n04`. This is design qualification only; execution and owner acceptance remain NotRun.

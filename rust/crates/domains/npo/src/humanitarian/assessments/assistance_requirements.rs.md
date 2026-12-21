# Ownership

This file owns the assistance requirements contract for Npo `humanitarian/assessments`. The planned target `src/humanitarian/assessments/assistance_requirements.rs` appears in the [pinned master](../../../NPO-DESIGN.md) at source line 1244.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1244](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1244).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. For assistance requirements, pin the humanitarian / assessments record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

**File-specific invariant:** File-specific design boundary preserves supplied assistance-requirement descriptor and original programme/source edition separated from review and actual benefit delivery. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
approved programme scope and consented operational evidence
   ↓
assistance requirements
   ↓
programme evaluation and safeguarding review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible assistance requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two mock requirements share category but distinct source programme IDs and review-coverage state. Reader metadata only, no assessment or assistance.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n04`. This is design qualification only; execution and owner acceptance remain NotRun.

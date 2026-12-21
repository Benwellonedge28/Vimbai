# Ownership

This file owns the humanitarian / assistance module surface contract for Npo `humanitarian/assistance`. The planned target `src/humanitarian/assistance/mod.rs` appears in the [pinned master](../../../NPO-DESIGN.md) at source line 1248.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1248](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1248).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. Expose the mapped local interfaces: `assistance_plan.rs`, `cash_assistance_binding.rs`, `education_assistance.rs`, `food_assistance.rs`, `medical_assistance.rs`, `shelter_assistance.rs`, `voucher_assistance_binding.rs`. Merely importing the module performs no persistence, notification or payment.

**File-specific invariant:** Inert owner-local facade preserves original assistance category/source and independently supplied review/delivery metadata, no clinical/personal data or assistance action. Import changes no financial or authority state. Exact direct Rust planned child contracts: assistance_plan.rs, food_assistance.rs, shelter_assistance.rs, medical_assistance.rs, education_assistance.rs, cash_assistance_binding.rs, voucher_assistance_binding.rs. Direct owner-local child contracts: `assistance_plan.rs.md`, `cash_assistance_binding.rs.md`, `education_assistance.rs.md`, `food_assistance.rs.md`, `medical_assistance.rs.md`, `shelter_assistance.rs.md`, `voucher_assistance_binding.rs.md`.

# Integration

```text
approved programme scope and consented operational evidence
   ↓
humanitarian / assistance module surface
   ↓
programme evaluation and safeguarding review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible humanitarian / assistance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two mock benefit descriptions share category label but different original programme and case IDs, one missing delivery pointer. Reader preserves metadata without award or outreach.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n04`. This is design qualification only; execution and owner acceptance remain NotRun.

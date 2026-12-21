# Ownership

This file owns the lib contract for Insurance `src`. The planned target `src/lib.rs` appears in the [pinned master](../INSURANCE-DESIGN.md) at source line 250.

Exact owning design pin: [rust/crates/domains/insurance/INSURANCE-DESIGN.md:250](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/insurance/INSURANCE-DESIGN.md#L250).

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For lib, pin the src record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

**File-specific invariant:** Crate root exposes owner-local Insurance descriptor and record surfaces, keeping product, policy, claim, evidence and observed settlement references distinct without applying underwriting decisions, medical advice, payment, or external actions; all 67 direct planned child contracts are registered and verified. Direct owner-local child contracts: `actuarial_integration/mod.rs.md`, `agriculture/mod.rs.md`, `asset_liability_integration/mod.rs.md`, `benefits/mod.rs.md`, `casualty/mod.rs.md`, `catastrophe/mod.rs.md`, `claims/mod.rs.md`, `coinsurance/mod.rs.md`, `commercial/mod.rs.md`, `commissions/mod.rs.md`, `compatibility/mod.rs.md`, `compliance_integration/mod.rs.md`, `consistency/mod.rs.md`, `continuous_processing/mod.rs.md`, `contract_groups/mod.rs.md`, `coverage/mod.rs.md`, `credit_insurance/mod.rs.md`, `customer_service/mod.rs.md`, `diagnostics/mod.rs.md`, `disability/mod.rs.md`, `disclosures/mod.rs.md`, `distribution/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `financial_effects/mod.rs.md`, `foundation/mod.rs.md`, `fraud_integration/mod.rs.md`, `governance/mod.rs.md`, `group_insurance/mod.rs.md`, `health/mod.rs.md`, `indicators/mod.rs.md`, `intelligence/mod.rs.md`, `life/mod.rs.md`, `measurement_integration/mod.rs.md`, `microinsurance/mod.rs.md`, `migration/mod.rs.md`, `motor/mod.rs.md`, `mutual/mod.rs.md`, `offline/mod.rs.md`, `parametric/mod.rs.md`, `parties/mod.rs.md`, `policies/mod.rs.md`, `policy/mod.rs.md`, `portfolios/mod.rs.md`, `ports/mod.rs.md`, `premiums/mod.rs.md`, `pricing/mod.rs.md`, `products/mod.rs.md`, `profiles/mod.rs.md`, `property/mod.rs.md`, `queries/mod.rs.md`, `quotations/mod.rs.md`, `reconciliation/mod.rs.md`, `recoveries/mod.rs.md`, `reinsurance/mod.rs.md`, `reporting/mod.rs.md`, `reserves/mod.rs.md`, `risk_integration/mod.rs.md`, `social_insurance/mod.rs.md`, `surety/mod.rs.md`, `takaful/mod.rs.md`, `taxation_integration/mod.rs.md`, `taxonomy/mod.rs.md`, `temporal/mod.rs.md`, `transport/mod.rs.md`, `underwriting/mod.rs.md`, `verification/mod.rs.md`.

# Integration

```text
durable legacy and current operation evidence
   ↓
lib
   ↓
qualification and corrective review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I08](../INSURANCE-ACCEPTANCE-164.md#i08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Given two synthetic policy/claim catalogue rows with equal display amount but independent original record identities and one missing supplied receipt pointer, assert root read projection keeps the records and receipt coverage distinct without making an underwriting decision or payment.

Original acceptance trace: `rust/crates/domains/insurance/INSURANCE-ACCEPTANCE-164.md#i08`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the lib contract for Pensions `src`. The planned target `src/lib.rs` appears in the [pinned master](../PENSIONS-DESIGN.md) at source line 274.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:274](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L274).

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For lib, pin the src record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

**File-specific invariant:** Expose only the exact declared local Pensions interface families, keeping scheme and pension entitlement evidence distinct from legal ownership, approval, actual payment, independent assurance and accounting effects. Direct owner-local child contracts: `accounting_integration/mod.rs.md`, `actuarial_integration/mod.rs.md`, `annuities/mod.rs.md`, `approvals/mod.rs.md`, `audit_integration/mod.rs.md`, `beneficiaries/mod.rs.md`, `benefits/mod.rs.md`, `capabilities.rs.md`, `compatibility/mod.rs.md`, `compliance/mod.rs.md`, `concurrency/mod.rs.md`, `configuration.rs.md`, `contributions/mod.rs.md`, `diagnostics/mod.rs.md`, `economic_events/mod.rs.md`, `eligibility/mod.rs.md`, `employment/mod.rs.md`, `entitlements/mod.rs.md`, `error.rs.md`, `evidence/mod.rs.md`, `foundation/mod.rs.md`, `funding/mod.rs.md`, `governance/mod.rs.md`, `insurance_integration/mod.rs.md`, `international/mod.rs.md`, `interoperability/mod.rs.md`, `investment_integration/mod.rs.md`, `liabilities_integration/mod.rs.md`, `member_accounts/mod.rs.md`, `membership/mod.rs.md`, `migration/mod.rs.md`, `offline/mod.rs.md`, `operations/mod.rs.md`, `ownership_integration/mod.rs.md`, `payroll_integration/mod.rs.md`, `pension_assets/mod.rs.md`, `pension_obligations/mod.rs.md`, `persistence/mod.rs.md`, `portability/mod.rs.md`, `privacy/mod.rs.md`, `projections/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `reporting/mod.rs.md`, `retirement/mod.rs.md`, `risk_integration/mod.rs.md`, `schemes/mod.rs.md`, `security_integration/mod.rs.md`, `service/mod.rs.md`, `settlements/mod.rs.md`, `social_security/mod.rs.md`, `sponsors/mod.rs.md`, `synchronisation/mod.rs.md`, `taxation_integration/mod.rs.md`, `transfers/mod.rs.md`, `treasury_integration/mod.rs.md`, `types.rs.md`, `validation/mod.rs.md`, `valuation_integration/mod.rs.md`, `verification/mod.rs.md`, `version.rs.md`, `vesting/mod.rs.md`, `withdrawals/mod.rs.md`, `workflows/mod.rs.md`.

# Integration

```text
scoped member and scheme records
   ↓
lib
   ↓
authorized statement review and delivery
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P07](../PENSIONS-ACCEPTANCE-164.md#p07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy pension evidence catalogue has a report Prepared, an independent transfer acknowledgement without settlement, and an unresolved member reference. Keep all distinct status types and original scheme references; no payment, identity or posting is inferred.

Original acceptance trace: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p07`. This is design qualification only; execution and owner acceptance remain NotRun.

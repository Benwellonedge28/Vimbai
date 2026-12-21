# Ownership

This file owns the security integration module surface contract for Pensions `security_integration`. The planned target `src/security_integration/mod.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 2054.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. Expose only mapped direct local interfaces: `security_context.rs`, `resource_descriptor.rs`, `permission_requirements.rs`, `member_access.rs`, `administrator_access.rs`, `employer_access.rs`, `trustee_access.rs`, `auditor_access.rs`, `regulatory_access.rs`, `sensitive_operation.rs`, `authorisation_reference.rs`, `enforcement_result.rs`. The separate [privacy sibling](../privacy/mod.rs.md) owns the original privacy references: `data_classification.rs`, `data_minimisation.rs`, `consent_reference.rs`, `purpose_limitation.rs`, `sensitive_attributes.rs`, `beneficiary_privacy.rs`, `actuarial_anonymisation.rs`, `retention_requirements.rs`, `restricted_disclosure.rs`, `member_export.rs`, `deletion_constraints.rs`. Those eleven remain distinct sibling contracts and are not re-exported as direct security integration children. Importing the module does not advance a business state.

# Integration

```text
scoped member and scheme records
   ↓
security integration module surface
   ↓
authorized statement review and delivery
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible security integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verify the twelve exact direct security integration children and the eleven separately owned privacy references. A missing or wrong-owner descriptor leaves reviewed scope and receipt metadata unchanged; importing the facade does not grant or disclose anything.

Apply [P07](../../PENSIONS-ACCEPTANCE-164.md#p07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

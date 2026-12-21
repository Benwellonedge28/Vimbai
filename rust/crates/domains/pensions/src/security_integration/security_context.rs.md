# Ownership

This file owns the security context contract for Pensions `security_integration`. The planned target `src/security_integration/security_context.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 2055.

Exact planned placement: [pinned master](../../PENSIONS-DESIGN.md) at source line 2055; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For security context, pin the security integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Reconciliation rule: A security-context metadata record preserves only the supplied context-reference ID, version and evidence class, not credentials, personal attributes or authorization decisions.

# Integration

```text
scoped member and scheme records
   ↓
security context
   ↓
authorized statement review and delivery
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible security context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy report context C1 edition 2 holds an opaque evidence-reference E1 with no decision record; read C1/E1 metadata and decision absent, no report issuance.

Apply [P07](../../PENSIONS-ACCEPTANCE-164.md#p07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

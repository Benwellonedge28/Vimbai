# Ownership

This file owns transfer restrictions for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1183; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 1183 specifies src/virements/transfer_restrictions.rs.

Required behavior: Reject prohibited movement of protected funding unless qualified exception is supplied separately.

Reconciliation rule: The transfer restriction-reference record preserves supplied rule-document edition and scope as opaque metadata without determining statutory permissibility.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
transfer restrictions for Public Finance
   ↓
authorised budget, Treasury or fiscal reporting consumer
```

# Scalability

No semantic limit is imposed on qualified fiscal periods, budget lines or commitments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, fiscal cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, fiscal period, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `PF70-05` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1536; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock request V1 cites restriction document R2 revision 3 and no review; read R2 revision 3 and review absent.

PF70-05 (NotRun): A capital-restricted receipt arrives while unrelated operating expenditure has capacity but no eligible funds. Expected: Do not authorise prohibited use or assume unrestricted cash; expose restricted source and reason.


---



### Revision 70: Transfer Restrictions For Public Finance

**Planned; NotRun.** `src/virements/transfer_restrictions.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 1183.

Reject prohibited movement of protected funding unless qualified exception is supplied separately.

Acceptance: PF70-05 (NotRun): A capital-restricted receipt arrives while unrelated operating expenditure has capacity but no eligible funds. Expected: Do not authorise prohibited use or assume unrestricted cash; expose restricted source and reason.

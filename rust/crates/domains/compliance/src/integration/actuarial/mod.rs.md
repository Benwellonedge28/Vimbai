# Ownership

This file owns the integration / actuarial module surface contract for Compliance `integration/actuarial`. The planned target `src/integration/actuarial/mod.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 2410.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Source owners retain mutations and decisions. An acknowledgement, signal, attachment, checksum, formula or amount agreement cannot independently qualify another owner's facts, coverage or effects. Current audience approval gates each read. Expose mapped local interfaces: `actuarial_assumption_reference.rs`, `actuarial_compliance_evidence.rs`, `actuarial_projection_reference.rs`, `actuarial_valuation_reference.rs`, `model_validation_reference.rs`. Importing them does not activate policy or perform an external action.

Retain supplied calculation-reference metadata independently from completeness and adoption state.

# Integration

```text
qualified owner evidence and approved source scope
   ↓
integration / actuarial module surface
   ↓
scoped independent control assessment
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible integration / actuarial module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ReceiptMismatch`, `AssuranceUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SubjectRef`, `Edition`, `OwnerReceipt`, `EvidenceCoverage`, `PolicyRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A calculation reference C1 exists but result evidence is absent; facade reports unconfirmed adoption.

Apply [Q](../../../COMPLIANCE-ACCEPTANCE-162.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

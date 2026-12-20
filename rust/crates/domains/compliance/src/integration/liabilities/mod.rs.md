<!-- Src Integration Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src integration liabilities module surface and declared child composition, including `liability_compliance_evidence.rs`, `liability_reference.rs`, `obligation_measurement_reference.rs`. The pinned owner design declares `src/integration/liabilities/mod.rs` at line 2424.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Source owners retain mutations and decisions. An acknowledgement, signal, attachment, checksum, formula or amount agreement cannot independently qualify another owner's facts, coverage or effects. Current audience approval gates each read. Expose mapped local interfaces: `liability_compliance_evidence.rs`, `liability_reference.rs`, `obligation_measurement_reference.rs`. Importing them does not activate policy or perform an external action. Keep the previously verified interfaces `liability_compliance_evidence.rs`, `liability_reference.rs`, `obligation_measurement_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified owner evidence and approved source scope
   ↓
Src Integration Liabilities composition boundary
   ↓
scoped independent control assessment
~~~

# Scalability

No semantic limit is imposed on eligible integration / liabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ReceiptMismatch`, `AssuranceUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SubjectRef`, `Edition`, `OwnerReceipt`, `EvidenceCoverage`, `PolicyRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid event indicates an Accounting request but no committed receipt. An assessment displays pending evidence, not a posted transaction or passed control. Exercise the composition with the verified neighboring interfaces `liability_compliance_evidence.rs`, `liability_reference.rs`, `obligation_measurement_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

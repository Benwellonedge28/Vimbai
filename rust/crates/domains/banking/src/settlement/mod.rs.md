# Ownership

This file owns classification of settlement evidence for a scoped imported observation.

# Does not own

This file does not own applying funds, journal posting or initiating payment.

# Invariants

Cleared feed labels do not establish settlement. The proof must qualify for the same scoped original ID, currency and amount.

# Integration

~~~text
statement observation and matched evidence
   ↓
settlement qualification
   ↓
Accounting handoff
~~~

# Scalability

Bound in-scope evidence matching; report incomplete results explicitly.

# Determinism

Select the fixed matching cut and original identities, not signature order or display values.

# Resource safety

Read existing evidence only; do not invoke a provider or apply amounts.

# Errors

SettlementProofMissing differs from SettlementProofMismatch.

# Serialization

Carry observation_id, optional proof_ref and state separately from application and posting receipts.

# Testing

Proposed; NotRun. USD 100 cleared without proof yields Observed only; no application or posting is emitted.

Provenance: pinned owner source, line 1719; original design case `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#F`.

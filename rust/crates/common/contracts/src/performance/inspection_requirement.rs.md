## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `performance/performance_status.rs`; the rest waits for a user that needs it.

<!-- Contracts inspection requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the inspection requirement contract in Common Contracts `performance`. Planned Rust target: `src/performance/inspection_requirement.rs`. See pinned Common Contracts design at source line 688. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Reference approved administrative criterion/receipt only, no physical instruction. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified provider and recipient evidence
   ↓
Contracts inspection requirement contract
   ↓
Contract performance descriptions
~~~

# Scalability

No semantic limit is imposed on valid performance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `obligation_ref`, `deliverable_ref`, `quantity`, `unit`, `outcome`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Partial performance and financial authority (NotRun).** Qualified service contract calls for ten units at USD2.50. Document seven performed, beneficiary independently accepts six. Record four not yet accepted, including one delivered pending review; eligible proposed amount is USD15.00. Positive approval, draft invoice or payment notification cannot prove applied settlement or Ledger commitment. Accounting independently recognizes any effect. Verify the inspection requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.

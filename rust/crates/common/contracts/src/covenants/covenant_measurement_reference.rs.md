## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contracts covenant measurement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the covenant measurement reference contract in Common Contracts `covenants`. Planned Rust target: `src/covenants/covenant_measurement_reference.rs`. See pinned Common Contracts design at source line 675. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Bind owner-approved measure/cutoff and compatible basis. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved covenant terms and owner measurements
   ↓
Contracts covenant measurement reference contract
   ↓
Contract covenant qualification
~~~

# Scalability

No semantic limit is imposed on valid covenants records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `covenant_ref`, `measure_ref`, `threshold`, `as_of`, `state`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Partial performance and financial authority (NotRun).** Qualified service contract calls for ten units at USD2.50. Document seven performed, beneficiary independently accepts six. Record four not yet accepted, including one delivered pending review; eligible proposed amount is USD15.00. Positive approval, draft invoice or payment notification cannot prove applied settlement or Ledger commitment. Accounting independently recognizes any effect. Verify the covenant measurement reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

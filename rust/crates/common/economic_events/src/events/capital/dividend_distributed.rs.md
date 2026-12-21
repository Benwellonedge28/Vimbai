<!-- Dividend distributed in economic events; planned design only, no implementation claimed. -->

# Ownership

This file owns the dividend distributed rule and qualification boundary within events. The pinned owner design declares `src/events/capital/dividend_distributed.rs` at line 664.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Verify independently observed distribution and who actually received it. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. A distribution evidence record of 10 references declaration D. Keep declaration reference and receipt evidence separate; missing receipt remains unresolved rather than assumed paid.

# Integration

~~~text
Equity and owner-qualified cash observations
   ↓
Dividend distributed in economic events
   ↓
Capital event descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/capital records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `issuer_ref`, `measure`, `receipt`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** A distribution evidence record of 10 references declaration D. Keep declaration reference and receipt evidence separate; missing receipt remains unresolved rather than assumed paid.

<!-- Qualify liability reference in departmental financial references; planned design only, no implementation claimed. -->

# Ownership

This file owns liability reference administrative evidence status, stable source links and retained decisions in departmental financial references.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Reference recognized obligation amount, remaining balance and time without collecting or paying. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped financial references source references
   ↓
Qualify liability reference in departmental financial references
   ↓
Authorized departmental financial references reviewer
~~~

# Scalability

Page by the stable liability reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior liability reference readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `source_ref`, `book_ref`, `as_of`, `amount_currency`, `commitment_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-D, verify the exact liability reference evidence and independent status. **Charging, costing and finance (NotRun).** At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete.

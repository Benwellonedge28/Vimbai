# Ownership

This file owns the instruments / debt / notes module surface contract in Financial Instruments `instruments/debt/notes`. Planned Rust target: `src/instruments/debt/notes/mod.rs`. See pinned [Financial Instruments design](../../../../FINANCIAL-INSTRUMENTS.md) at source line 485. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../../FINANCIAL-INSTRUMENTS.md) at source line 485; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `medium_term_note`, `promissory_note`, `treasury_note`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Promissory and treasury note references are typed separately rather than inferred from a common title. Explicit child contracts: `medium_term_note.rs`, `promissory_note.rs`, `treasury_note.rs`.

# Integration

```text
Approved note issuer and terms
   ↓
instruments / debt / notes module surface
   ↓
Note descriptors
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/debt/notes records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `issue_ref`, `amount_currency`, `term_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two definitions labelled Note with distinct kinds remain distinct in the family read view.

See [D142-C](../../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.

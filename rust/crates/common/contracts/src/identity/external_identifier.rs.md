## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `identity/contract_id.rs`, `identity/contract_revision_id.rs`; the rest waits for a user that needs it.

<!-- Contracts external identifier contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the external identifier contract in Common Contracts `identity`. Planned Rust target: `src/identity/external_identifier.rs`. See pinned Common Contracts design at source line 434. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Maintain publisher/scope and original version without forced merge. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified record identity producers
   ↓
Contracts external identifier contract
   ↓
Contract identity resolution
~~~

# Scalability

No semantic limit is imposed on valid identity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `namespace`, `scoped_id`, `revision`, `source_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Contract identity, version and parties (NotRun).** Two companies reuse document number C-1 and display the same venue/class labels. Qualified contract identity includes exact approved owner scope and revision, so no merge. Changing a Book profile preserves original term identities and grants no action rights. A clause link to the wrong annex edition does not qualify despite identical text. Verify the external identifier result tracks its own scoped evidence; an unavailable owner result stays unresolved.

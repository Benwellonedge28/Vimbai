## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contracts classification validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification validation contract in Common Contracts `classification`. Planned Rust target: `src/classification/classification_validation.rs`. See pinned Common Contracts design at source line 446. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Reject invalid profile or unknown classification without fallback. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved taxonomy and context
   ↓
Contracts classification validation contract
   ↓
Contract classification metadata
~~~

# Scalability

No semantic limit is imposed on valid classification records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `classification_ref`, `term_ref`, `edition`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Contract identity, version and parties (NotRun).** Two companies reuse document number C-1 and display the same venue/class labels. Qualified contract identity includes exact approved owner scope and revision, so no merge. Changing a Book profile preserves original term identities and grants no action rights. A clause link to the wrong annex edition does not qualify despite identical text. Verify the classification validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.

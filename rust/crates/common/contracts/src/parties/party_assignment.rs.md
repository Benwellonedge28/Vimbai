## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`Party` and `PartyRole`: a role and a reference the owner keeps. Names are not held, and a shared name never makes two parties one.

| Rule | Where it is tested |
| --- | --- |
| A sale has one seller and one buyer who are not the same | `a_sale_has_one_seller_and_one_buyer_who_are_not_the_same` in `amendments/amendment_validation.rs` |

<!-- Contracts party assignment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the party assignment contract in Common Contracts `parties`. Planned Rust target: `src/parties/party_assignment.rs`. See pinned Common Contracts design at source line 452. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Assign approved role without creating access grants. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Independent identity and capacity sources
   ↓
Contracts party assignment contract
   ↓
Contract parties and roles
~~~

# Scalability

No semantic limit is imposed on valid parties records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `party_ref`, `capacity`, `role`, `scope`, `revision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Contract identity, version and parties (NotRun).** Two companies reuse document number C-1 and display the same venue/class labels. Qualified contract identity includes exact approved owner scope and revision, so no merge. Changing a Book profile preserves original term identities and grants no action rights. A clause link to the wrong annex edition does not qualify despite identical text. Verify the party assignment result tracks its own scoped evidence; an unavailable owner result stays unresolved.

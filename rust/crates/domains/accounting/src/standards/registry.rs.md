<!-- Accounting registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/standards/registry.rs` responsibility in the Accounting design. Validate immutable edition IDs, source citations, admission approvals and release history; unsupported editions remain inert. The Rust file is not present at the pinned baseline. Standards implementation at 2187ba1: configuration replacement deletes the old row before creating its successor; the compliance route defaults omitted validation rows to pass and replaces stored checks for the organization within the queried rows. Those legacy outcomes are not qualified evidence. Preserve compatibility explicitly; the new results must not inherit these defaults.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` before evaluation. Validate immutable edition IDs, source citations, admission approvals and release history; unsupported editions remain inert. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Approved framework editions and jurisdiction classifications
   ↓
Accounting registry contract
   ↓
Selected versioned requirement set
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `PendingConfiguration or RuleConflict` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Edition lookup / NotRun.** A known catalog label is present, but no approved edition covers this entity, date and purpose. Return PendingConfiguration. On later approved activation, earlier decisions replay under the old pinned edition. Separate synthetic fixture: Reuse the display label of registry on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.

## As built, 2027-01-02

Built in `standards/registry.rs`. Tested by `an_admitted_edition_is_immutable_and_an_unapproved_one_inert`.

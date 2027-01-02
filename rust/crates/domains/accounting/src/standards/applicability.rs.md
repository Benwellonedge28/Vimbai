<!-- Accounting applicability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/standards/applicability.rs` responsibility in the Accounting design. Resolve the approved edition using exact jurisdiction, entity classification, reporting purpose, framework authority and cutoff. Unsupported scope is NotApplicable only when an approved rule establishes it; otherwise PendingConfiguration. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` before evaluation. Resolve the approved edition using exact jurisdiction, entity classification, reporting purpose, framework authority and cutoff. Unsupported scope is NotApplicable only when an approved rule establishes it; otherwise PendingConfiguration. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Approved framework editions and jurisdiction classifications
   ↓
Accounting applicability contract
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

**Proposed; NotRun.** **Edition lookup / NotRun.** A known catalog label is present, but no approved edition covers this entity, date and purpose. Return PendingConfiguration. On later approved activation, earlier decisions replay under the old pinned edition. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped applicability evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `standards/applicability.rs`. Tested by `a_known_label_without_an_approved_edition_asks_for_configuration`.

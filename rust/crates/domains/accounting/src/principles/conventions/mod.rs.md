<!-- Accounting conventions contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/conventions/mod.rs` responsibility in the Accounting design. Collect convention results as explicit qualification signals; a convention cannot override the approved framework or change facts. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `BookScope, BasisId, EffectiveRange, EvidenceSnapshot` before evaluation. Collect convention results as explicit qualification signals; a convention cannot override the approved framework or change facts. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Authorized accounting basis, facts and issuer evidence
   ↓
Accounting conventions contract
   ↓
Recognition and reporting basis
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `UnqualifiedBasis or ScopeMismatch` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `BookScope, BasisId, EffectiveRange, EvidenceSnapshot` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Basis and timing / NotRun.** A qualified USD 120 January service invoice is paid in February. Under the fixture accrual basis, recognition is in January; the approved cash-basis view reflects the independently verified February outflow. Neither changes the other view or leaks personal Book transactions. Separate synthetic fixture: An evidence owner records same-currency amounts but only one has presentation convention approval. Report the independent outcome for each, not global approval.

## As built, 2027-01-02

Built in `principles/conventions.rs`. Tested by `a_signal_does_not_change_the_treatment`.

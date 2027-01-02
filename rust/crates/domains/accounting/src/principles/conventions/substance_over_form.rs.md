<!-- Accounting substance over form contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/conventions/substance_over_form.rs` responsibility in the Accounting design. Use qualified arrangement facts and documented rationale to propose treatment; preserve stated contract label and source evidence without treating the label as decisive. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `BookScope, BasisId, EffectiveRange, EvidenceSnapshot` before evaluation. Use qualified arrangement facts and documented rationale to propose treatment; preserve stated contract label and source evidence without treating the label as decisive. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Authorized accounting basis, facts and issuer evidence
   ↓
Accounting substance over form contract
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

**Proposed; NotRun.** **Basis and timing / NotRun.** A qualified USD 120 January service invoice is paid in February. Under the fixture accrual basis, recognition is in January; the approved cash-basis view reflects the independently verified February outflow. Neither changes the other view or leaks personal Book transactions. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped substance over form evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `principles/conventions/substance_over_form.rs`. Tested by `a_lease_that_transfers_control_is_a_sale`.

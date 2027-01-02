<!-- Accounting transitions contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/standards/transitions.rs` responsibility in the Accounting design. Use staged old/new evaluation, approved effective transition and linked reconciliations. Do not rewrite previously published or approved output in place. The Rust file is not present at the pinned baseline. Standards implementation at 2187ba1: configuration replacement deletes the old row before creating its successor; the compliance route defaults omitted validation rows to pass and replaces stored checks for the organization within the queried rows. Those legacy outcomes are not qualified evidence. Preserve compatibility explicitly; the new results must not inherit these defaults.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `ConfigurationRevision, EffectiveCut, OriginalEdition, CandidateEdition, ChangeId` before evaluation. Use staged old/new evaluation, approved effective transition and linked reconciliations. Do not rewrite previously published or approved output in place. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Approved change and pinned historical decision revision
   ↓
Accounting transitions contract
   ↓
Scoped staging, verification and publication decision
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `StaleRevision or ActivationBlocked` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `ConfigurationRevision, EffectiveCut, OriginalEdition, CandidateEdition, ChangeId` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Interrupted replacement / NotRun.** Stop after staging successor configuration but before activation. Prior approved edition stays active. Replay with stale expected revision is blocked; when the authorized revision is atomically activated, preserve both historical edition audit trails. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped transitions evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `standards/transitions.rs`. Tested by `an_interrupted_replacement_keeps_the_old_edition`.

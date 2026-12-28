# Contract term semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Contract identity is independent of immutable revision. Terms bind parties, direction, resource, scope and validity. Consideration may be monetary or nonmonetary; a promise is not a settlement. Conditions evaluate to satisfied, unsatisfied or unresolved using supplied evidence; unresolved never activates an obligation. Schedules use pinned calendar conventions and explicit resource budgets. Amendment lineage preserves effective and recorded time, rejects cycles and retains historical terms. Evidence digests establish byte correspondence only, not consent or enforceability. Acceptance: backdated amendment, missing party, unknown trigger, noncash consideration and calendar revision. Legal enforcement, workflow, settlement and accounting remain external.

## Batch 47 supplemental contract
See `OBLIGATION-LIFECYCLE-CONTRACT.md` for lifecycle, evidence and boundary acceptance cases. Existing semantics remain controlling.


## Batch 108 reconciliation

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.


See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` for the 21 individual contract dispositions and 5150 arithmetic reference checks. No status promotion.

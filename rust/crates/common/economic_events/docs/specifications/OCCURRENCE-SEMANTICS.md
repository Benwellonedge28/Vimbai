# Economic occurrence semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Occurrence identity is scoped and independent of amount or ledger transaction identity. Facts describe resource, quantity, direction and parties with explicit unit and provenance. Effective, observed and recorded times are distinct; none alone proves ledger order. Taxonomy references are versioned and extensible. Causal edges require evidence, reject dangling endpoints and causal cycles; temporal order alone is insufficient. Effect references distinguish proposed, observed and externally verified committed status; only authoritative ledger receipts establish financial commitment. Conflicting observations are preserved. Acceptance: identical amounts with distinct occurrence IDs, late recording, unknown kind, causal cycle and proposed effect incorrectly labelled committed. Accounting owns recognition; Database and ledger-core own durable financial commitment.

## Batch 47 supplemental contract
See `OCCURRENCE-EVIDENCE-CONTRACT.md` for lifecycle, evidence and boundary acceptance cases. Existing semantics remain controlling.


## Batch 108 reconciliation

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.


See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` for the 21 individual contract dispositions and 5150 arithmetic reference checks. No status promotion.

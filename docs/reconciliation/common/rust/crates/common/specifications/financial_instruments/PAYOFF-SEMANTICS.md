# Instrument payoff semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Instrument identity binds namespace and immutable term revision, not ticker. Debt terms identify principal, coupon convention and maturity; missing fixing remains unresolved. Equity terms describe class rights without asserting holdings. Collective instruments describe units and redemption rights without calculating NAV. Derivative payoff expressions use exact decimal or rational arithmetic: a simple call payoff is max(S-K,0) times qualified notional multiplier, with compatible units and currency. Contingent obligations retain trigger evidence, expiry and cap. Cash-flow candidates are not settlement or postings. Historical revisions preserve effective and recorded time. Classification evidence is not an accounting verdict. Acceptance: reused ticker, missing fixing, payoff at strike, unknown guarantee trigger, restricted redemption and historical term replay. Financial Mathematics owns numerical conventions; Valuation owns measurement.

## Batch 47 supplemental contract
See `INSTRUMENT-TERMS-AND-SETTLEMENT-CONTRACT.md` for lifecycle, evidence and boundary acceptance cases. Existing semantics remain controlling.


## Batch 108 reconciliation

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.


See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` for the 21 individual contract dispositions and 5150 arithmetic reference checks. No status promotion.

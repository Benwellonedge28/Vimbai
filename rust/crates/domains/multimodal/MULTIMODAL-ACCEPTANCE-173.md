# Ownership

This file owns acceptance for 842 new Multimodal file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

[Current capture service](src/capture.rs) persists received status and explicitly does not queue a reader on creation. Its organize transition accepts a qualified-looking proposal and sets the capture status; that state is not a durable ledger receipt. Preserve legacy shape and require reviewed typed evidence for qualified handoff.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Multimodal qualification and recovery
   ↓
authorized document, Wire and Accounting consumers
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live provider contacts, unrelated disclosures or modification of authoritative financial data.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

M03: retain both source spans for differing invoice totals and require review before accounting handoff.

Pinned owner: `rust/crates/domains/multimodal/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## M01

**NotRun.** A document capture is saved without a recognition provider. Status remains received and reviewable; no placeholder fields or speculative entry are posted.

## M02

**NotRun.** Upload loses a final page after storing two ranges. Resume the missing page only; extraction remains incomplete and there is no silent partial approval.

## M03

**NotRun.** Two observed invoice totals disagree: retain both linked spans, mark unresolved and require review before any accounting handoff.

## M04

**NotRun.** Correct USD150 to USD105; preserve original observation and correction. Approval of the old evidence cannot post the new amount and review creates only a draft candidate.

## M05

**NotRun.** Revoke access after indexing. Searching or exporting cannot reveal titles, spans, snippets or presence, while authorized audit retains a minimally scoped reference.

## M06

**NotRun.** Lose reply after durable owner application but before capture status update. Lookup original owner receipt and repair the capture reference without any duplicate financial posting.

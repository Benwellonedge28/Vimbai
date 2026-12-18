# currency.rs design contract

**Contract:** TRUST9-039 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/currency.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact currency metadata and meaning to observation cut, treat rate proof as separately owned.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankCurrencyUnknown yields no qualified conversion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-039-A1

Equal numbers with different currencies are distinct typed values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Name directed quote path and calendar cut

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9c3b784e961a967346b109a45e2ecfe3f73e5d53`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking FX reads; quote authority independent

**Typed input and preconditions:** Observed cut, direct/inverse/cross rule version, directed pair, quoted amount and method scale; pinned legacy chooses direct then inverse then USD path..

**Required result:** Keep exact target rounding per qualified method and evidence used for every leg; no settlement implication.

**Failure/no-effect boundary:** No rate fallback without scoped provenance; if exact eligible path missing, no qualified value.

**Acceptance cases (NotRun):**

- B112-18-A: Eligible direct rate suppresses inverse and cross candidates.
- B112-18-B: Where direct missing, explicit inverse/cross path qualifies only with complete quote lineage and matching cut.

# hash_chain.rs design contract

**Contract:** TRUST6-109 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/hash_chain.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify canonical bytes and predecessor links under exact codec/genesis rules. Distinguish local prefix from separately pinned whole frontier.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ChainFrontierIncomplete when expected terminal link missing. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-109-A1

Drop final entry: prefix may verify, separately qualified full frontier must fail. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Proof versus authenticity

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `af6e101fc01bb67ca67d6980dae0ba59e1bd15f2`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Core owns digest-chain computation, checkpoint owners supply authoritative anchored head.

**Typed input and preconditions:** LedgerId, CanonicalVersion, OrderedEntryDigests, TrustedCutRef.

**Required result:** Verify expected sequence and ancestry using original encoding; authorize reads independently.

**Failure/no-effect boundary:** Hash equality alone proves neither current scope nor full coverage; mismatch halts qualification.

**Acceptance cases (NotRun):**

- B101-03-A: One-character mutation changes verified chain result.
- B101-03-B: Identical prefix with missing final entry cannot pass a full-cut proof.

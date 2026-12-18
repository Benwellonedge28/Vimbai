# double_entry.rs design contract

**Contract:** TRUST6-108 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/double_entry.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep exact Money validation separate from compatibility input conversion. Require exact equality of debit and credit in their admitted representation.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvalidMovement on imbalance; never round to pass. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-108-A1

Exact debits 0.10 plus 0.20 match 0.30 and refuse credit 0.29. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Pure scoped balance check

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `16c54f9c3e16f6af4c693f9d31a2503030928714`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Core verifies arithmetic; Ledger Services confirms actual posting.

**Typed input and preconditions:** JournalIntentId, Lines(AccountRef, Side, Money, Currency), BalancePolicyRev.

**Required result:** Validate per declared same-currency requirement, without persistence. Foreign currency needs explicitly approved conversion evidence in a qualified profile.

**Failure/no-effect boundary:** No rounding or auto-plug for discrepancy; return exact mismatch separately from any writer disposition.

**Acceptance cases (NotRun):**

- B101-02-A: Debit .10+.20 equals credit .30.
- B101-02-B: A one-minor-unit difference and unsupported currency mix both fail before effects.

# provision.rs design contract

**Contract:** TRUST8-085 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/provision.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate exact reported allowance, transition plan, reviewed proposal and posted effect. Preserve idempotent operation keys.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableProvisionEvidenceMissing prevents finalized outcome. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-085-A1

Create plan without owner receipt; report still proposed and repeat does not duplicate. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Prove allowance basis before qualification

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c948a50214c04b9bc5ec9adb7167d1bf4133acff`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables qualifies proposal; Accounting and Ledger Services own interpretation/effect

**Typed input and preconditions:** Cut, exact source AR set, PolicyRev, proposal digest and optional owner receipt; pinned creation uses compatibility ladder and may accept caller total..

**Required result:** Return versioned covered proposal and independent journal proof when actually committed.

**Failure/no-effect boundary:** Legacy default or equal amount alone cannot certify custom-policy provenance.

**Acceptance cases (NotRun):**

- B113-15-A: Eligible custom-policy candidate20 with matching qualified journal certifies allowance20.
- B113-15-B: Default legacy amount20 remains unqualified for custom rule without exact basis receipt.

# disclosure.rs design contract

**Contract:** TRUST6-052 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/export/disclosure.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Build only reader-authorized minimum summary of qualified bundle; omit private evidence.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EvidenceDisclosureUnqualified yields no private projection. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-052-A1

Authorized and unauthorized readers receive differing projections without any private leak. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Disclose narrow verified evidence to intended audience

[Review scope](../../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `6adbaf8c7f8be86007d5a45d56ed5f2f53ad135f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security disclosure and authorized export host

**Typed input and preconditions:** VerifiedApproval, current recipient authority and disclosure revision; pinned summary omits people, roles, network policy and signed payload..

**Required result:** Return minimum typed summary with original revision and proposal digest; no signed bytes included on summary path.

**Failure/no-effect boundary:** Authorized receipt verification alone does not authorize summary delivery or increase disclosure scope.

**Acceptance cases (NotRun):**

- B112-01-A: Eligible reviewer sees named revision and quorum without signed document or network policy.
- B112-01-B: Wrong audience obtains neither full bundle nor protected summary.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/domains/security/src/access_evidence/export/disclosure.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/access_evidence/export/disclosure.rs#L8). The pinned summary API exposes a constrained administrative projection, not the underlying approval document. The local SECURITY_CONTRACT remains proposed and owner review is outstanding.

Reconciliation rule: A summary of an already independently verified approval descriptor must disclose only the documented scope/revision summary; a summary cannot independently qualify an approval, a current grant or a financial posting.

File-specific proposed acceptance (NotRun): Compare fictional approval descriptors containing identical public revision metadata but distinct private reviewer labels. Their permitted summary projections remain identical and no reviewer labels or underlying documents appear.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/access_evidence/export/disclosure.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/disclosure.rs). Start at the pinned review anchor **fn summary**, line 9; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/access_evidence/export/disclosure.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1076 · rust/crates/domains/security/src/access_evidence/export/disclosure.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/disclosure.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/disclosure.rs.md)

Source Git blob: 6adbaf8c7f8be86007d5a45d56ed5f2f53ad135f. Companion SHA-256: d6280f2b7d3bd3856eb9c1db35556ef79c67e6eb8c7150a2441a0caf82e9463d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn summary, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/disclosure.rs#L9)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

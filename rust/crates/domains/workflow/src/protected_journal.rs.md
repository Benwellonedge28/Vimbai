# protected journal.rs

**Contract:** TRUST5-074 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/src/protected_journal.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind prepared intent, approvals and current Security decision to exact Book and journal payload; the existing authorized downstream owner posts and issues outcome.

## Boundary

Workflow owns process state; Runtime coordinates work and effect owners confirm actual outcomes.

## Failure

ProtectedJournalDecisionStale refuses dispatch; uncertain prior outcomes are resolved independently.

## Acceptance fixture TRUST5-074-A1

Change proposed exact Money after approval; no write. Retry original through lost reply with exactly one confirmed post.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/workflow/src/protected_journal.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/protected_journal.rs). Start at the pinned review anchor **struct ReviewBinding**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/workflow/src/protected_journal.rs:13` (`struct ReviewBinding {`): Protected journal module declares a review binding record separate from a durable ledger effect receipt.

Revision 72 source evidence: Pinned source rust/crates/domains/workflow/src/protected_journal.rs (blob 09892f18e6a7dac04e795c29018e384aafc8dea3): ReviewBinding includes authority revision, command SHA-256, operation key SHA-256 and expiry. The review module exposes start, approve and approved_at.

Required behavior: Preserve exact authorization binding and independently qualified Ledger Services receipt. Review is not posting, even for a completed vote sequence.

Revision 40 source observation at 2187ba166dcc (blob 09892f18e6a7dac04e795c29018e384aafc8dea3): Exposes ReviewBinding and approve/approved_at methods over workflow records.

Proposed protected behavior: Approval pins canonical journal digest, scope and authorized actor; revision invalidation prevents later reuse. Posting receipt is separate.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Administrative review history preserves original review reference and bound edition while recorded decision and independent posting receipt remain distinct.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/workflow/src/protected_journal.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic review record R remains present but no independently supplied journal receipt exists; view shows reviewed record and posting unresolved.

Proposed acceptance IDs RQ07, RQ10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.

WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority. WA72-16 (NotRun): A configured approval policy requires two distinct eligible votes but one actor submits twice and a deadline passes. Expected: Repeated vote contributes once, expiry prevents approval finalization, and expired evidence remains in history.


---

[Original pinned companion retained verbatim above.]

---

# F1608 · rust/crates/domains/workflow/src/protected_journal.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/protected_journal.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/protected_journal.rs.md)

Source Git blob: 09892f18e6a7dac04e795c29018e384aafc8dea3. Companion SHA-256: b7e9dba6d8a404ea140a5124fbefd850fce78388fe5bd6bf73620295a5c923ad.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/Cargo.toml): vimbai_service_workflow. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct ReviewBinding, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/protected_journal.rs#L13)
- [fn require_guard, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/protected_journal.rs#L21)
- [struct JournalReview, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/protected_journal.rs#L35)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 72: Business execution evidence

Pinned source rust/crates/domains/workflow/src/protected_journal.rs (blob 09892f18e6a7dac04e795c29018e384aafc8dea3): ReviewBinding includes authority revision, command SHA-256, operation key SHA-256 and expiry. The review module exposes start, approve and approved_at.

Proposed: Preserve exact authorization binding and independently qualified Ledger Services receipt. Review is not posting, even for a completed vote sequence.

Acceptance: WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority. WA72-16 (NotRun): A configured approval policy requires two distinct eligible votes but one actor submits twice and a deadline passes. Expected: Repeated vote contributes once, expiry prevents approval finalization, and expired evidence remains in history.

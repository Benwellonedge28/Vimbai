# tests.rs design contract

**Contract:** TRUST8-122 · **Owner lane:** Access Control · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/tests.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Cover governed exact comparisons, scoped default, deny precedence and incomplete mandatory proof with owner no-dispatch oracle.

## Boundary and compatibility

Permission facts do not replace the exact current Security decision or downstream owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AbacIsolationRegression if comparison or stale data broadens scope. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-122-A1

Budget cutoff, explicit deny and malformed required payload all produce no positive authority. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/access-control/abac/src/tests.rs:17](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/access-control/abac/src/tests.rs#L17).

Observed source: Pinned legacy parity test comments distinguish legacy permissive default from newer strict-default fixture coverage.

Required boundary: Test reporting must classify each executed fixture by its explicitly selected policy profile and distinguish legacy parity evidence from separate current protected-path qualification; source inspection is not test execution.

**File-specific proposed acceptance (NotRun):** Two isolated fixture run descriptors name Legacy and Strict profiles; without executed result records both are NotRun, and a legacy pass observation cannot qualify an unrelated strict-profile case.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/access-control/abac/src/tests.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/tests.rs). Start at the pinned review anchor **fn amount_rule**, line 10; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/abac/src/tests.rs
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

## F1631 · rust/crates/platform/access-control/abac/src/tests.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/tests.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/tests.rs.md)

Source Git blob: 4f029b7470e34d7b25ffc9d8b732ab24e4dc05d8. Companion SHA-256: 9321d306df81d40be1dd0abd26f404b38e1028ef62d551039cdf1dbe96772d10.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml): vimbai_abac. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn amount_rule, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/tests.rs#L10)
- [fn store, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/tests.rs#L18)
- [fn context, L62](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/src/tests.rs#L62)

Local test declarations located: 19; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: ABAC compatibility and protected-policy tests

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## ABAC compatibility and protected-policy tests

### 14.1 Document identity

**Work package** ABAC compatibility and protected-policy tests · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/tests.rs` · **Design path** `rust/crates/platform/access-control/abac/src/tests.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `4f029b7470e34d7b25ffc9d8b732ab24e4dc05d8` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** ABAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own deterministic unit fixtures for compatibility behavior and the separately approved protected policy interfaces.

### 14.3 Existing implementation

Legacy compatibility suite covers coercion, warn and approval result flags, priority, predicates, content shape, and organisation scope. Tests are source evidence and were reviewed here.

### 14.4 Architectural design

Legacy tests permit approvals/warnings and invalid type under permissive defaults, and treat missing and null similarly for presence. Assert separately that strict policy provenance and obligation handling refuse unverified or missing required evidence.

### 14.5 Directory and file structure

Keep evaluator-local tests here and add independent API/SQL integration coverage to their owning harnesses.

### 14.6 File-level specifications

Use std test functions and existing JSON fixtures for legacy. Construct typed strict fixtures via the same validated interface as the policy compiler.

### 14.7 Behavioural contracts

Repeat deterministic evaluation against a fixed trusted clock and explicit revision. Verify complete outcomes, including error, obligations and evidence, for both positive and negative cases.

### 14.8 Data contracts

Fixture scope IDs and policy inputs are synthetic and must preserve typed distinctions. Do not borrow real Book data or production keys.

### 14.9 Financial invariants

Test posting-adjacent values as exact typed inputs. Ledger correctness belongs to ledger suites.

### 14.10 Error handling

Verify typed errors on invalid state and unchanged snapshot after failed changes. Test harness reports assertion failure via normal Rust test.

### 14.11 Integration

The unit suite runs without a store, hosted service or identity provider. End-to-end policy refresh and revocation need the consumer/provider harness.

### 14.12 Migration

Keep old vectors named as compatibility tests while adding strict cases. Remove the compatibility corpus only when owners approve retirement.

### 14.13 Security and privacy

Test wrong-scope, unverified or stale evidence without publishing protected data. Retain deterministic redacted diagnostics.

### 14.14 Resource management

Use bounded generated fixture depth and work under test runner settings. Exact assertions do not depend on host clocks.

### 14.15 Implementation sequence

Land strict interface contract → add focused fixtures and property corpus → link real integration suites.

### 14.16 Verification

Plan approval_cannot_manufacture_grant, exact_threshold_preserves_large_adjacent_values, disabled_rule_does_not_enter_active_snapshot. Include fixture variants for changed order and negative boundary cases.

### 14.17 Acceptance criteria

D4 requires finalized owning strict signatures. Acceptance requires both compatibility and strict suites to produce the declared outcomes.

### 14.18 Outstanding decisions

No runtime tests executed or design freeze. Integration readiness depends on policy and storage owners.

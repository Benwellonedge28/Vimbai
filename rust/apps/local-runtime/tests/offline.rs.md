# offline.rs design contract

**Contract:** TRUST9-026 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/local-runtime/tests/offline.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify offline pending identity and meaning across loss and restoration of link, resolve remote effects separately.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OfflineFixtureSettlementMissing cannot prove commit. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-026-A1

Reconnect without owner receipt keeps provisional state and operation ID. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 112: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/local-runtime/tests/offline.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/tests/offline.rs). Start at the pinned review anchor **const PASSWORD**, line 24; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/local-runtime/tests/offline.rs:405` (`the_bookkeeping_is_still_there_after_a_full_restart`): The pinned local-runtime test checks bookkeeping survives a restart.

Revision 49 source observation at 2187ba166dcc (blob f7aa29b6c720d7a8c56fdd8d6facc39ee7c37fe8): Dedicated offline suite exists.

Proposed protected behavior: Assert force-stop/reopen and actual readback on configured backend; distinguish environment missing from pass.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Restored record identity and observed local persistence do not independently establish external synchronization or owner receipt.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/local-runtime/tests/offline.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): A mock local cut contains R1 at restart while remote outcome is unknown; retain original local reference and leave remote status unknown.

Proposed acceptance IDs OF04, OF11, OF12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0592 · rust/apps/local-runtime/tests/offline.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/tests/offline.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/tests/offline.rs.md)

Source Git blob: f7aa29b6c720d7a8c56fdd8d6facc39ee7c37fe8. Companion SHA-256: 2dcda837fa6e46ea7734226068615911e503cdde36c1925e2e57921b7b677940.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/Cargo.toml): vimbai_local. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [const PASSWORD, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/tests/offline.rs#L24)
- [fn binary, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/tests/offline.rs#L26)
- [fn announced_port, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/local-runtime/tests/offline.rs#L40)

Local test declarations located: 7; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

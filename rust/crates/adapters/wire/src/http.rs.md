# http.rs design contract

**Contract:** TRUST8-026 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/wire/src/http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Map declared HTTP requests to typed scoped owner intents and safe dispositions; unknown outcomes retain original identity.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WireEffectUnknown never maps as successful commit or fresh retry. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-026-A1

Lose owner reply: outward original reference remains and no replacement effect request. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/wire/src/http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/http.rs). Start at the pinned review anchor **fn through**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/adapters/wire/src/http.rs:9` (`fn through(f: fn(&str) -> Result<String, String>, payload: &Value) -> Result<Value, String> {`): Wire adapter converts parsed JSON values into serialized strings for shared endpoint wrappers and converts returned strings back to values.

Revision 43 source observation at 2187ba166dcc (blob 5553d4a36856de35326e6e03fb8583ec33f35638): Wraps assurance JSON functions as serde_json value endpoints.

Proposed protected behavior: Keep response compatibility; new exact encoding and validation negotiates version before parsing numbers or mapping optional fields.

Revision 36 source observation at 2187ba166dcc (blob 5553d4a36856de35326e6e03fb8583ec33f35638): pension_from_json forwards to pension_json through the view macro.

Proposed protected behavior: Keep legacy aliases equivalent; qualified output requires explicit separately negotiated representation and retains its evidence class.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Versioned wire shape and result provenance remain explicit; a successfully decoded result is not independent evidence of a committed financial effect.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/adapters/wire/src/http.rs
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

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Original response shape carries no proof of settlement or recognition.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic parsed calculation result has valid JSON and no owner receipt; report decoded calculation only, posting unresolved.

Proposed acceptance IDs DX07, DX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP07, IP15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0656 · rust/crates/adapters/wire/src/http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/http.rs.md)

Source Git blob: 5553d4a36856de35326e6e03fb8583ec33f35638. Companion SHA-256: ee0d208278353e5acb7d5b942fe73853070c474330886cdb33257822282e2a1b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/Cargo.toml): vimbai_bridge. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn through, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/http.rs#L9)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

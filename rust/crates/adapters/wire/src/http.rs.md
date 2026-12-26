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

---

## Reconciled contract: HTTP calculator adaptation and error projection

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## HTTP calculator adaptation and error projection

### 14.1 Document identity

**Work package** HTTP calculator adaptation and error projection · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/wire/src/http.rs` · **Design path** `rust/crates/adapters/wire/src/http.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5553d4a36856de35326e6e03fb8583ec33f35638` · **Review** complete

**Authority and responsible component** Wire HTTP facade adapts parsed values. The API server owns route and transport policy.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own conversion from parsed HTTP calculator input to endpoint-specific wire projection. Share the calculator and response contract with stable string callers.

### 14.3 Existing implementation

`through` serializes the incoming Value, calls a string handler, then parses the response. `view!` generates service wrappers, and the API calculator registry selects them. A parsed Value has already lost duplicate-key evidence, so strict validation must happen at or before the request parser.

### 14.4 Architectural design

Select a shared typed adapter by registered operation and version. Keep old wrappers during compatibility migration. Return structured failures to the API without changing business calculators or accepting authorization attributes through requests.

### 14.5 Directory and file structure

`http.rs` owns parsed adapters, `lib.rs` shared wire policy, `assurance.rs` endpoint mappings, and API `lib.rs` raw body/version selection. Update actual route bindings as each version is qualified.

### 14.6 File-level specifications

Propose `adapt(operation, version, input: &ValidatedValue, budget) -> Result<WireProjection, WireError>`. `ValidatedValue` carries the schema version and proof of raw input validation and cannot be constructed by generic clients.

### 14.7 Behavioural contracts

Validate schema match before delegation. Read public input only and reject unsupported versions. Use a single typed conversion within the endpoint path. Preserve deterministic output and ensure the caller sees the projected result for the requested version.

### 14.8 Data contracts

Fields and response shape are schema-owned. Refer to canonical wire rules for exact decimal strings, IDs and null/absence. Compatibility-only approximate fields are explicit projections.

### 14.9 Financial invariants

Output cannot become ledger evidence without a separate domain contract and persistence workflow. No money rounding at this layer.

### 14.10 Error handling

Return unsupported version, field validation, calculation failure or invalid projector output distinctly. Include normalized field path only. Transport owns HTTP status mapping.

### 14.11 Integration

After strict raw parse, dispatch to the versioned adapter, then serialize under the selected response budget. Verify normal route registration and preserve compatibility with current Value-taking endpoints.

### 14.12 Migration

Freeze current wrapper responses for legacy versions. Replace string round trips incrementally after typed route/schema parity. Raw-input strictness may require a new contract version where legacy requests would be refused.

### 14.13 Security and privacy

Prevent body facts from becoming authenticated context. Redact protected field values and mark corrupt response schema as server failure. Use no storage or entitlement authority.

### 14.14 Resource management

Apply API-configured maximum body size, decode work, response size and cancellation. Avoid serializing the same accepted value twice for new versions.

### 14.15 Implementation sequence

Inventory wrapper bindings → stage typed inputs and errors → migrate one route and compare fixtures → qualify remaining selected versions.

### 14.16 Verification

Plan `http_and_string_callers_share_typed_projection`, `duplicate_keys_fail_before_value_materialization`, `wrong_version_does_not_dispatch`, and `response_schema_violation_is_typed`.

### 14.17 Acceptance criteria

Acceptance requires actual registered routes and legacy contract fixtures to match; exact version round trips preserve precision. D4 requires complete per-wrapper schema mapping.

### 14.18 Outstanding decisions

Map remaining assurance and application wrapper consumers and approve route-specific compatibility decisions. No tests or freeze.

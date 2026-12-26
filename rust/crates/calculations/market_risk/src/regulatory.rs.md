# Modeled capital and liquidity ratios

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The five ratios against their least values | `regulatory_ratios_match_the_service` |
| A shortfall is not in order | `a_shortfall_flags_non_compliance_and_prompts_action` |

**Open, for the owner:** CET1 is measured with Tier 1 capital, because the request has no figure for common equity.

Pinned source: [rust/crates/calculations/market_risk/src/regulatory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/regulatory.rs). Git blob `17f1d60a9dcf8405b03ffba371359fabff2e620e`.

**Observed at the pin.** calculate compares supplied Tier1/total capital to RWA, leverage to assets and liquidity to net loans, with zero guards and threshold flags.

**Implementation and preservation contract.** Keep legacy flags distinct from authoritative compliance, filing or approved policy.

**Acceptance and floor.** Change each denominator independently, test zero RWA and threshold crossing.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/market_risk/src/regulatory.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/regulatory.rs). Start at the pinned review anchor **struct RegulatoryRatio**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/market_risk/src/regulatory.rs:8` (`pub struct RegulatoryRatio {`): The regulatory-ratio calculation declares a typed calculated ratio record.

Revision 41 source observation at 2187ba166dcc (blob 17f1d60a9dcf8405b03ffba371359fabff2e620e): Regulatory module provides calculation results only.

Proposed protected behavior: Freeze numerator/denominator classification, policy version and observation cut; absent denominator not compliant and no inferred current statutory thresholds.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Separate ratio record identity, input source edition and calculation basis from competent review or regulatory acceptance; ratio returned is not proof of compliance.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/market_risk/src/regulatory.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock two ratio results with identical value, one with missing source reference; preserve their distinct provenance and no regulatory acceptance is reported.

Proposed acceptance IDs IV09, IV10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0774 · rust/crates/calculations/market_risk/src/regulatory.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/regulatory.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/regulatory.rs.md)

Source Git blob: 17f1d60a9dcf8405b03ffba371359fabff2e620e. Companion SHA-256: 82cd0e7623cc823d46ae935e9fdb523a42a04415f32a66daf246d24a250dfc3c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/Cargo.toml): vimbai_market_risk. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct RegulatoryRatio, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/regulatory.rs#L8)
- [fn new, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/regulatory.rs#L17)
- [struct RegulatoryRequest, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/regulatory.rs#L29)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

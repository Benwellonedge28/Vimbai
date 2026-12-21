# Shared SHA-256 digest

Pinned source: [rust/crates/common/src/hash.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/hash.rs). Git blob `d594ca880ce8314235789b428afc40426067b420`.

**Observed at the pin.** sha256_hex computes a canonical hexadecimal digest of provided bytes via one compression implementation with published vectors.

**Implementation and preservation contract.** Preserve byte-exact digest and do not treat unsalted digest as authentication or a signed receipt. No code changes in this pass.

**Acceptance and floor.** Published vectors including empty input and multi-block input; byte-change fixture changes digest.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/src/hash.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/src/hash.rs#L13). The pinned helper exposes a text digest compatibility interface; its return type alone does not encode artifact scope, predecessor coverage or authority.

Reconciliation rule: Keep compatibility output unchanged; interpretation as artifact-integrity evidence requires separately qualified input identity and coverage and cannot prove an authoritative record. Preserve ML08 (NotRun).

File-specific proposed acceptance (NotRun): Use two inert evidence descriptors with equal digest text label but one missing predecessor/head coverage reference. Preserve the incomplete status of that descriptor, without hashing real contents or claiming chain verification.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/common/src/hash.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs). Start at the pinned review anchor **fn sha256_hex**, line 13; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 46 source observation at 2187ba166dcc (blob d594ca880ce8314235789b428afc40426067b420): Hash implementation is reused by integrity and Identity.

Proposed protected behavior: A digest has meaning only with typed input domain and canonical bytes; not authority or completeness by itself.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

## Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/src/hash.rs
   ↓
authorized domain or financial reader
```

## Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

## Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

## Testing

Proposed acceptance IDs ML08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0866 · rust/crates/common/src/hash.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs.md)

Source Git blob: d594ca880ce8314235789b428afc40426067b420. Companion SHA-256: 7d384aeb37b04947cbc472e51ddf3a375ca1be59f0c9656e554b62e93fe12c18.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn sha256_hex, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs#L13)
- [fn state_for, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs#L21)
- [const ROUND_CONSTANTS, L84](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/hash.rs#L84)

Local test declarations located: 2; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

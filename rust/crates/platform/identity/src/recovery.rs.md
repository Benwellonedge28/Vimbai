# recovery.rs

**Contract:** TRUST5-108 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/recovery.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Consume recovery verifier once with scoped challenge and receipt. Keep secret material out of logs and telemetry.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

RecoveryCodeAlreadySettled cannot create second decision.

## Acceptance fixture TRUST5-108-A1

Interrupted acknowledgment plus retry preserves one recovery decision.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Prevent double redemption after cutover

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `309f0dcef6d4d75f7feaa65508ce998b8d9f0629`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns recovery material and authoritative redeemed state.

**Typed input and preconditions:** PrincipalId, RecoveryEpoch, protected hash reference, exact consumed marker and terminal receipt..

**Required result:** Preserve only approved storage of hashes and authenticated authoritative redemption state; compare receipt lineage once.

**Failure/no-effect boundary:** No plaintext export or recreation of consumed eligibility. Missing authoritative status blocks use.

**Acceptance cases (NotRun):**

- B105-22-A: Independently verified eligible code redeems once after approved migration.
- B105-22-B: Already consumed code remains blocked; restoring older source copy cannot reenable it.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/recovery.rs:141](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/recovery.rs#L141).

Observed source: Pinned recovery module exposes a representation-shape compatibility boundary, not independently verified recovery acceptance.

Required boundary: Recovery report must distinguish candidate format/category and externally confirmed eligibility, disposition and session result; recognition of a shape does not prove a valid recovery credential. No actual code values, issuance or consumption instructions. Historical TA06/TA12 remain NotRun.

**File-specific proposed acceptance (NotRun):** A fabricated recovery-request summary has candidate-format label but no external verification or owner outcome. Keep pending/unverified, no recovery, secret activity or session change.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/recovery.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs). Start at the pinned review anchor **const DIGITS**, line 22; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/identity/src/recovery.rs (blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629): Pinned helpers issue and find against recovery-code representations while higher-level durability and protection have separate owners.

Required behavior: Use qualified atomic lifecycle transitions for proof consumption and recovery outcome. Never treat proof helper matching as account or Book write access.

Revision 45 source observation at 2187ba166dcc (blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629): Recovery code authorizes sign-in in place of a factor proof.

Proposed protected behavior: Consume once with durable receipt; do not convert recovery into elevated Book approval or trusted device enrollment.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/recovery.rs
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

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Proposed acceptance IDs TA06, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


---




---

## F1674 · rust/crates/platform/identity/src/recovery.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs.md)

Source Git blob: 309f0dcef6d4d75f7feaa65508ce998b8d9f0629. Companion SHA-256: d6426288033805b4f6d504ff4415945c3eb2d0f649ce919b21852aa95f88480c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const DIGITS, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs#L22)
- [const COUNT, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs#L26)
- [const ALPHABET, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs#L29)

Local test declarations located: 5; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/identity/src/recovery.rs (blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629): Pinned helpers issue and find against recovery-code representations while higher-level durability and protection have separate owners.

Proposed: Use qualified atomic lifecycle transitions for proof consumption and recovery outcome. Never treat proof helper matching as account or Book write access.

Acceptance: IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


## Canonical documentary recovery boundaries — proposed future compatibility architecture (NotRun)

This append reconciles seven archive-tracked planned contracts into the existing adjacent `recovery.rs.md` companion. The pinned flat Rust source remains the sole active implementation root ([owner tree, line 1653](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1653)); no nested source/module or duplicate companion is created. Existing source/API and earlier documentation are retained byte-for-byte. A future split is a separate compatibility-tested migration proposal; this design-only consolidation does not approve it.

The owner matrix ([lines 1703–1716](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1703)) distinguishes Platform Identity's account evidence, Security's protective policy, Domain Identity's economic evidence, Books' decryption and financial recovery owners, and Runtime's infrastructure recovery. This documentary clarification neither changes nor executes those responsibilities. In particular, an account-recovery observation is not authorization, Book decryption, a device writer grant or a financial effect. Governing Security approval and operational implementation are still outside this proposed documentation.

### Integration and typed status boundary

```text
independently owned opaque case/evidence/decision references
   ↓
existing recovery companion: documentary compatibility boundaries
   ↓
qualified administrative status projection
```

No semantic limit is imposed on scoped administrative case records. Use externally configured resources and stable source revisions for bounded deterministic projections; preserve prior evidence on partial reads. No raw proofs, secrets, credentials, actual authorization decisions, account recovery methods, or handling of material is added by this append. Persist or exchange only opaque scoped references, versioned status markers and explicit unknown state. A reference's presence does not establish independent qualification. Errors preserve unresolved state and return no confidential contents. Synthetic fixtures below use inert documentary records only and remain NotRun.

### Device-loss status boundary

Original documentary design: `rust/crates/platform/identity/src/recovery/account/device_loss_recovery.rs.md` (archive SHA-256 `9c744294c8c72dc30e8c3240e2f54159aebf58d8756edf2e5a77ee2f7eae11d2`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1676](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1676). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** Device-loss case evidence is scoped to the independently supplied account-recovery status. Its presence or even confirmed owner status does not imply Book-key recovery, device write authority, economic identity evidence or unrelated restoration.

**Proposed isolated documentary acceptance (NotRun):** Toy device-loss case DL1 contains confirmed account-owner status and separate Book/device-owner statuses Unknown. The view shall preserve the account status independently and leave Book and device status unresolved; no grant or operation is created.

Original acceptance reference: `IA74-01` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

### Assisted-case approval evidence binding

Original documentary design: `rust/crates/platform/identity/src/recovery/assisted/approval_binding.rs.md` (archive SHA-256 `73e1495dd17e51bb0789402c69e72706f49dd14fc4646037661d8000d98d03da`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1683](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1683). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** The documentary record binds opaque approval requirement and owner decision references to the declared recovery category, principal-reference scope and original case identity. A compatibility label is not a satisfied obligation, final decision or permission. No proof material is returned.

**Proposed isolated documentary acceptance (NotRun):** Toy case AP1 has a compatibility Allowed label but an externally recorded approval requirement Pending and decision Unknown. Its view reports Pending, no qualified dispatch or grant, and contains no proof content.

Original acceptance reference: `IA74-10` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

### External single-use outcome record boundary

Original documentary design: `rust/crates/platform/identity/src/recovery/codes/code_consumption.rs.md` (archive SHA-256 `ca94f2d2cbf577d32b40f12e5e91c09bac93eae237396530a87f374df9de3577`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1669](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1669). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** Read-side outcome evidence from the existing responsible owner retains the original operation reference and separately qualified terminal-status marker. The catalogue does not consume, generate, verify, replace or store recovery material; a repeated original reference may not be presented as a second owner effect.

**Proposed isolated documentary acceptance (NotRun):** Toy historical event EC1 appears twice with the same original operation reference and the same opaque terminal receipt reference. The documentary projection shows one effect reference, never two; no credentials, tokens or validation operations are present.

Original acceptance reference: `IA74-01` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

### Reconciliation status evidence

Original documentary design: `rust/crates/platform/identity/src/recovery/lifecycle/reconciliation.rs.md` (archive SHA-256 `f05932d12c82f25768708f968b0953bb2eff3b31f2d0faa7476c6e70174604c7`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1692](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1692). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** The documentary reconciliation view retains the original scoped operation reference, the independently supplied owner outcome reference and explicit unresolved status when evidence is absent. An unqualified label or missing reply is not a completion or failure receipt.

**Proposed isolated documentary acceptance (NotRun):** Toy case RC1 has original operation reference O1, a missing reported outcome and an unrelated owner result for O2. Preserve RC1 as Unresolved and do not attach O2 or infer completion.

Original acceptance reference: `IA74-01` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

### Completion status evidence

Original documentary design: `rust/crates/platform/identity/src/recovery/lifecycle/recovery_completion.rs.md` (archive SHA-256 `647285d0d5bef2a4fd069f1ed3b6b6e998437efdb36b4a00d975ffbc303abd21`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1690](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1690). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** Completion is a qualified externally supplied owner status, separate from partial documentary milestones. Where owner outcome is missing or not qualified, the view remains PartiallyResolved or Unknown. The view does not complete recovery, establish identity or confer access.

**Proposed isolated documentary acceptance (NotRun):** Toy case CP1 has supplied preparatory status Recorded and final-owner status Unknown. The view retains both and reports completion Unqualified, with no completed case or grant created.

Original acceptance reference: `IA74-01` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

### Recovery request documentary identity

Original documentary design: `rust/crates/platform/identity/src/recovery/recovery_request.rs.md` (archive SHA-256 `2c953b73101d8a8011e1b38f9d52747b25b8d972ac161da4459dd580157988a7`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1656](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1656). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** A recorded request retains the scoped principal reference, original operation reference and declared recovery category separately from all owner qualification and outcome evidence. Requests are inert metadata, never proof or permission.

**Proposed isolated documentary acceptance (NotRun):** Toy request R1 and R2 share local label but belong to different scope references; keep distinct cases, original operation and requested category, with owner status Unknown. No recovery is initiated.

Original acceptance reference: `IA74-01` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

### Independent result status boundary

Original documentary design: `rust/crates/platform/identity/src/recovery/recovery_result.rs.md` (archive SHA-256 `b5f123c7525a078b27770cd05a07e3f210240db991f57f9ec6f7d1b1020191b7`); exact planned master entry [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1661](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1661). Reconciled here as future compatibility documentation only, not an implemented nested source root.

**Invariant:** Externally supplied statuses for original owner event, replacement confirmation, and session-state observation remain separate and may each be unknown. A recovery outcome reference cannot establish Book decryption, unrelated permissions or economic identity evidence.

**Proposed isolated documentary acceptance (NotRun):** Toy result RS1 has original-event status Recorded, replacement-confirmation Unknown, session-state Unknown and Book status Unknown. Its projection does not collapse these into a completed restoration or new grant.

Original acceptance reference: `IA74-01` in `rust/crates/platform/books/PROFILE-ACCEPTANCE.md`; the historical case remains a proposed owner acceptance, not an executed test or authority approval.

<!-- Standard ten-section synopsis, owner-approved formatting only; not a superseding policy. -->

# Ownership

This file owns the existing flat recovery companion and its documentary compatibility boundaries for the seven mapped recovery records, preserving their earlier source trace and original acceptance references. This standard-format synopsis retains the legacy title, prior sections and full approved documentary append; no source migration is authorized.

# Does not own

This file does not own Device or credential operations, authentication methods, Security policy, access grants, Book decryption, economic identity, actual recovery completion or execution, and the nested replacement module tree. Existing owner responsibilities remain distinct.

# Invariants

Keep original case/request identity, declared scope, independently supplied owner status, preparation status and result references separate. Missing or unqualified owner outcome cannot establish a completed recovery or unrelated grant. All seven historic planned records remain mapped to this one existing flat companion.

# Integration

```text
Independently owned opaque case and review evidence references
   ↓
Existing flat recovery.rs documentary companion
   ↓
Scoped administrative status readers and independent owner review
```

# Scalability

No semantic limit is imposed on eligible opaque documentary case and evidence references. Bounded review reads may be incomplete; preserve explicit coverage and stable continuation rather than manufacturing a completed outcome.

# Determinism

Fix original case identity, scope, source revision and independent observation status. Equal input references yield equal documentary projections; later observations append to, not reinterpret, historical records.

# Resource safety

Safe Rust design only for subsequent independently approved documentary read boundaries; no collection of secrets, credentials or private evidence payloads. Keep read resources bounded and protect incomplete review from being treated as complete.

# Errors

Distinguish absent, malformed, stale, conflicting or incomplete administrative references and unknown owner outcome. A failed documentary check cannot change authentication, recovery status or permissions.

# Serialization

Logical scoped original case reference, operation/category reference, source revision, separately supplied owner observation and result reference, review completeness. Preserve unknown/absent explicitly; no credential or recovery mechanism schema introduced.

# Testing

Proposed isolated documentary acceptance (NotRun): two fictional same-label cases in different scopes remain distinct; a preparatory observation with missing final-owner outcome is unqualified, not completed. The seven historical operational cases remain held and NotRun; no actual recovery, credential or grant operation is performed.

 
# Ownership

Batch143 master-ownership clarification for **existing** flat module root `rust/crates/platform/identity/src/recovery.rs`; source SHA-256 e1697b64f7deec9fd36fda859196da1b8e02b8461e19928fdf31d5dc72a9329b, existing companion predecessor SHA-256 378a7b552f392ad9ae876dc90def48fdb79066faebd0ad8d47154f460cb2121a. The pinned PLATFORM-IDENTITY-DESIGN.md lines 331–335 expressly retain accounts.rs as the module root declaring nested modules, prohibit competing accounts/mod.rs, and apply same rule to claims.rs and recovery.rs. This owner-local companion remains the flat root contract; child documentary placements are planned without modifying Rust.

Direct nested design references verified in composed preview:

- [recovery/account/mod.rs.md](recovery/account/mod.rs.md)
- [recovery/assisted/mod.rs.md](recovery/assisted/mod.rs.md)
- [recovery/codes/mod.rs.md](recovery/codes/mod.rs.md)
- [recovery/lifecycle/mod.rs.md](recovery/lifecycle/mod.rs.md)
- [recovery/recovery_case.rs.md](recovery/recovery_case.rs.md)
- [recovery/recovery_context.rs.md](recovery/recovery_context.rs.md)
- [recovery/recovery_method.rs.md](recovery/recovery_method.rs.md)
- [recovery/recovery_registry.rs.md](recovery/recovery_registry.rs.md)
- [recovery/recovery_request.rs.md](recovery/recovery_request.rs.md)
- [recovery/recovery_result.rs.md](recovery/recovery_result.rs.md)

# Does not own

No competing root mod.rs, runtime declarations, credential values, verification procedures, actual authorization or operational identity effect. Existing compatibility and all old design bytes remain unchanged.

# Invariants

Flat source root retained; nested companions are documentary. Synthetic recovery case response absent after request acknowledgement. Original case status stays unknown and no restored account or current credential eligibility inferred. Authority, result receipts and historical record identities remain distinct.

# Integration

```text
existing recovery.rs flat root and original record evidence
    ↓
planned nested documentary contracts
    ↓
Platform Identity owner/evidence consumers
```

# Scalability

No semantic limit is imposed on legitimate record references for independently reported recovery case lifecycle status and current authority evidence distinction. Read bounded references with explicit incomplete coverage.

# Determinism

Preserve original source identities, versions, recorded source position and result evidence; migration does not reinterpret historical records or upgrade authority.

# Resource safety

Safe Rust when implemented, synthetic opaque references only; no actual credential operations, private source values or live processing.

# Errors

Unknown or contradictory references remain explicit; missing child coverage does not establish migration completed, authentication qualified or restored account.

# Serialization

Use approved existing typed metadata primitives, not new active formats. Preserve source record IDs, revisions, status and opaque evidence citations.

# Testing

Proposed EXT143-FLAT-recovery (NotRun). Fixture: existing recovery.rs is retained byte-identical, all canonical children documented, no competing recovery/mod.rs. Expected: the exact module-root ownership remains consistent with master and prior contracts; actual source/module compilation and feature testing remain NotRun. Synthetic recovery case response absent after request acknowledgement. Original case status stays unknown and no restored account or current credential eligibility inferred.

---

## Reconciled contract: recovery.rs implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## recovery.rs implementation contract
Source: rust/crates/platform/identity/src/recovery.rs; blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629.
Evidence: Full source inspected (9,240 characters).

Status: D2 candidate; target D4. Pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Proposed interfaces, not existing APIs. Safe Rust; no arbitrary business ceilings. Operational budgets are validated deployment policy. Identity authority is deployment-scoped; Book access is separately authorized. Database transaction capability and consumers must be verified before freeze. No secrets in logs, debug, telemetry or public DTOs. Fail closed on unavailable authority; independent deployments remain operational.
### Ownership and interfaces
Own recovery code generation, normalization and verification; MFA transaction owns consumption. Proposed issue(principal, policy, entropy, key_handle) -> Result<RecoverySet, RecoveryFault>; verify(principal, generation, code, verifier_snapshot) -> Result<MatchedCode, RecoveryFault>. MatchedCode is not authentication authority. RecoverySet separates one-time display from durable verifiers; no Debug or general serialization for plaintext. Version code alphabet, length and count; legacy ten-character format retained only for compatibility. New entropy strength selected by approved policy, with rate limits and protected keyed verifiers. 256 is divisible by 32; existing modulo mapping is unbiased.
### Algorithm and persistence
Generate using fallible entropy; stop immediately on entropy error, bound collision retries by operational budget. Validate ASCII before folding aliases; reject malformed code before hashing (never hash empty fallback). Bind verifier to canonical principal, deployment, generation and code identifier with unambiguous encoding and domain separation. Use constant-time comparison and protected key handle; no raw code persistence. Atomically replace generation after recent strong proof; old generation revoked. Consume matching code by revision CAS in same transaction as challenge and audit; one winner under concurrency. Recovery requires primary authentication or explicitly governed account recovery, not a universal bypass. Restore reconciles generation and consumption watermark or revokes affected set. Offline use only against local authoritative state. No external delivery required.
### Acceptance
R1 entropy failure terminates with typed error. R2 duplicate draws bounded. R3 invalid Unicode and malformed input rejected. R4 code for different principal fails. R5 old generation fails after replacement. R6 concurrent use has one winner. R7 crash before commit preserves code; after commit cannot reuse. R8 no plaintext in persistent state. R9 lost device recovery does not bypass primary proof. R10 backup restore cannot resurrect spent code.

# Offline model

**Contract:** TRUST3-BK-13 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1920](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1920). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Admit local operation only under scoped configured evidence. Distinguish local persisted draft, pending authoritative effect and remotely acknowledged state; retain retry identity.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

OfflineEvidenceInsufficient for authority-sensitive effects without required current proof.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-13-A1)

Offline device opens an authorized local Book but cannot claim remote sync or a committed ownership change.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.

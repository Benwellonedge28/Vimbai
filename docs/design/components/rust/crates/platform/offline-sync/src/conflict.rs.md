

# Offline conflict planning and version fencing

## 14.1 Document identity

**Work package** Offline conflict planning and version fencing · P2, P8, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/conflict.rs` · **Design path** `docs/design/components/rust/crates/platform/offline-sync/src/conflict.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `479d8e8f36288a81b9a90d0cb122c6dbf5a5a213` · **Review** Complete conflict.rs and sync push caller read

**Authority and responsible component** Offline-sync owns encrypted operation replication and standalone device workflows. Tenancy owns membership, store owns durability and ledger-core owns posting.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own deterministic version compatibility and compatible nonfinancial loss declarations. Persistence executes the approved plan under one fence.

## 14.3 Existing implementation

Claim.parse uses a numeric helper then casts to i64. held picks the first matching row. plan uses the first matching entry from a running vector, although later transitions append to it. The current two-change test does not cover a third version for the same key. advance performs a separate upsert. Unmatched version for a listed lossy family can take the fallback even if the claimed version is ahead.

## 14.4 Architectural design

Use a validated claim and a keyed latest planned state under a scoped snapshot. Resolve conflict eligibility from verified versioned family/type metadata. Approve lossy behavior only for registered nonfinancial records whose transition contract permits it.

## 14.5 Directory and file structure

conflict.rs owns typed claims and pure planning. sync.rs owns authenticated protocol and storage submission. Provider owns unique revision rows and atomic commit.

## 14.6 File-level specifications

Propose parse_claim(payload) -> Result<Option<Claim>, InvalidClaim> and plan(snapshot, claims, budget) -> Result<BatchPlan, ConflictError>. Claims carry typed key, unsigned revision and declared operation. An opaque authenticated append is a separate action.

## 14.7 Behavioural contracts

Iterate input in order, resolve each key from the latest planned revision or scoped snapshot, compare exact canonical integers, and use checked increment for accepted transitions. Future revisions conflict. A stale claim in a permitted family requires explicit evidence of loss and cannot suppress the accepted transition. Replace staged state on each accepted claim. Return a conflict without a committable plan when any required transition fails.

## 14.8 Data contracts

Distinguish missing claim from declared malformed claim. A present version must be a validated nonnegative integer within the approved wire/backend range. Absence never defaults to zero on a declared claim. Record row uniqueness covers Book and complete logical key.

## 14.9 Financial invariants

Financial and immutable families cannot be overwritten by stale synchronization. Unknown family does not gain lossy behavior. Typed conflict metadata does not equal journal authority.

## 14.10 Error handling

Return invalid claim, malformed current record, duplicate current row, conflict, exhausted version and budget failure distinctly. Unsupported or corrupt state remains unavailable. Authorized device responses may name a bounded opaque key and versions.

## 14.11 Integration

Commit claims, versions, entries, sequence and audit through a single sync transaction, with expected state checked inside the storage fence. Full online/offline paths share the proposal. Resolve unknown commit through durable receipt.

## 14.12 Migration

Inventory duplicate and malformed version records, old coercions and approximate timestamps. Preserve old bytes for audit and accept a strict revision only after resolution. Keep the current allowlist as compatibility evidence rather than automatically authorizing every deployment record type.

## 14.13 Security and privacy

Validate cryptographic binding between versioned envelope, operation/record class and encrypted payload. Activity logs exclude payload contents and secret identifiers. Require authenticated Book and device context before reading versions.

## 14.14 Resource management

Use indexed lookup and one latest state per distinct key. Account by request byte, entry, key and comparison budgets. Check arithmetic before forming the write plan.

## 14.15 Implementation sequence

Define strict claim and exact revision semantics → implement pure staged planner → integrate atomic acceptance → migrate existing conflict records → qualify concurrency.

## 14.16 Verification

Plan third_consecutive_claim_observes_the_second, future_version_is_never_lossy, malformed_version_is_not_zero, overflow_rejects_batch, and stale_financial_version_never_publishes.

## 14.17 Acceptance criteria

D4 requires final checked wire format, typed family authority and storage fencing. Acceptance requires no partial mutations on any conflict and deterministic complete results for repeated keys.

## 14.18 Outstanding decisions

Agree which nonfinancial families permit declared loss and how signed envelopes establish type. No runtime tests or freeze.

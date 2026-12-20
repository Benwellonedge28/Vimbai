# Ownership

This file owns the stable named acceptance cases for planned Api Server contracts and compatibility with existing implementations. It does not certify their completion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

The [idempotency adapter](src/idempotency.rs) preserves opt-in compatibility and records request results; a recorded API response is not independent business evidence of posting. [Offline staging](src/offline_staging.rs) holds provisional commands under scoped owner decisions. Keep both active services and distinguish stage, admit and commit. The 25 adversarial fixture paths remain outside this documentation batch.

- `src/idempotency/mod.rs` (planned; not included yet) overlaps [idempotency.rs](src/idempotency.rs). Maintain the existing flat module until verified import and response compatibility supports a single atomic root move.
- `src/outbound/mod.rs` (planned; not included yet) overlaps [outbound.rs](src/outbound.rs). Maintain the existing flat module until verified import and response compatibility supports a single atomic root move.
- `src/pagination/mod.rs` (planned; not included yet) overlaps [pagination.rs](src/pagination.rs). Maintain the existing flat module until verified import and response compatibility supports a single atomic root move.
- `src/sockets/mod.rs` (planned; not included yet) overlaps [sockets.rs](src/sockets.rs). Maintain the existing flat module until verified import and response compatibility supports a single atomic root move.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Api Server qualification and recovery
   ↓
authorized application and domain service consumers
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live provider contacts, unrelated disclosures or modification of authoritative financial data.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

Enumerate route support before calling a scoped service. The fixture observes request count, exact response, independent receipt and durable effect count; missing business evidence cannot be filled by HTTP success. All following cases remain proposed, and require scoped assertions at the named owner boundary.

## A01

**NotRun.** A local profile omits an otherwise registered service: the qualified path returns unsupported without fabricating ready or forwarding elsewhere.

## A02

**NotRun.** An authenticated user with an active commercial plan no longer has the Book role. Deny the protected request and disclose no private resource metadata.

## A03

**NotRun.** Round-trip a scoped precise amount without rounding. After scope is changed, the old continuation is refused rather than exposing a different Book.

## A04

**NotRun.** A durable ledger commit loses its response. Resolve original operation to the existing receipt; cancellation cannot undo it, and calling the same intent again must not post twice.

## A05

**NotRun.** Two of three artifact chunks arrive, then recipient access is revoked. Retain staged progress but no new protected disclosure or completed business state.

## A06

**NotRun.** A three-item administrative batch has one applied, one denied and one unknown after interruption. Return individual statuses, not a blanket success.

## A07

**NotRun.** Inject an owner reply loss using a benign fake: verify exact same receipt and count after scoped lookup; no second write occurs.

## A08

**NotRun.** An endpoint saves a draft successfully while posting remains pending. Represent both facts and refuse to synthesize a commitment or silently change amounts.

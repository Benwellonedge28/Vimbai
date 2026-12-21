# Ownership

This file owns twelve verification scenarios that cross Database adapter and its consuming authorities.

# Does not own

This file does not own production approval, legal determinations, authority issuance, or ledger correctness.

# Invariants

For each scenario pin exact scope, configuration epoch, source cut and stable operation identity. Observe effects independently; a passing smoke test is not qualified proof of all required stages.

# Integration

```text
Authorized synthetic fixture
   ↓
Cross-component storage harness
   ↓
Observed scoped effect or explicit blocked outcome
```

# Scalability

No semantic limit is imposed on corpus size; include paginated and interrupted scenarios with exact count and lineage checks.

# Determinism

Use fixed fixture IDs, policy and cut, repeat with reordered worker delivery and retry where applicable.

# Resource safety

Use isolated synthetic stores; restrict credentials, query values and authorized data to fixture-only scope.

# Errors

Report Pass, Failed, Blocked and NotRun distinctly, including the provider, scope and verified phase.

# Serialization

Store only safe synthetic IDs, exact typed values, approved configuration reference and outcome evidence.

# Testing

## Handoff qualification

At the caller/provider boundary, record the original operation, provider admission and independent commit readback separately. For lost replies, assert one effect, same original receipt, and previous qualified read cut until resolution. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: 102 existing bodies passed (32 Ledger Core, 20 Ledger Services, 50 Database). Existing live PostgreSQL recovery returned early without an isolated server fixture. The following new acceptance scenarios were not run.

## DB110-01

**Contract | NotRun.** Require atomic posting receipt on a provider that declares only generic Graph support; reject before mutation and keep compatibility reads available without claiming a receipt.

## DB110-02

**Write | NotRun.** Two clients update expected revision 7. One may advance to 8. The winner loses the reply; resolve its original commit receipt and verify no revision 9 without a separate authorized intent.

## DB110-03

**Bytes | NotRun.** Interrupted three-chunk content stream returns incomplete. Resume at pinned generation and verify actual bytes. Round-trip exact high-precision Money, binary bytes and absent/null/zero fixtures.

## DB110-04

**Distributed | NotRun.** Writer A loses its lease during a partition and writer B is promoted. Reject A at the commit boundary even if it still accepts connections. If fencing cannot be proved, refuse protected writes.

## DB110-05

**Federation | NotRun.** An external Book has the same display name as a local Book. Preserve distinct IDs; import only approved artifacts, never inherit grants or infer that a remote receipt is the local commit.

## DB110-06

**Base | NotRun.** Two Books use the same local record ID and a tied timestamp. Scoped IDs still differ and the stable order produces no omission or duplicate after resume.

## DB110-07

**Integration | NotRun.** Cancel application work after provider submit. It remains unresolved until original effect lookup. Cache remains on last qualified cut; then update exactly once on the matching durable receipt.

## DB110-08

**Migration | NotRun.** Candidate totals match original, but a receipt references the wrong supplier and one edge has reversed direction. Reject activation and retain existing route and a trustworthy checkpoint.

## DB110-09

**Offline | NotRun.** A device submits an approved-at-capture operation after access revocation. Keep local provisional audit evidence, refuse new protected commit and do not grant writes when restoring its old backup.

## DB110-10

**Retention | NotRun.** A purge is staged, then a hold applies before deletion. Refuse purge of exact generation; leave policy decision and protected records intact and avoid claiming completed deletion.

## DB110-11

**Query | NotRun.** Page one under cut A, publish cut B and revoke access before page two. Resume must refuse; it cannot expose hidden rows or return cut B. Test tied sort keys and allowed disabled-index equivalent behavior.

## DB110-12

**Security | NotRun.** An earlier export approval does not allow a widened audience/filter. Changed scope is denied before creating output. Approved protected storage fails closed if required protection or current authority cannot be verified.

# Ownership

This file owns nine design acceptance scenarios for Accounting Principles and Standards qualification and migration.

# Does not own

This file does not own authoritative framework text, regulator approval, runtime implementation, or posting and external filing.

# Invariants

Capture same-cut rule and evidence populations, independent outcome checks and old versus candidate behavior. No unverified entry or mandatory omission can be upgraded to qualified.

# Integration

```text
Approved rule and evidence fixtures
   ↓
Accounting qualification acceptance harness
   ↓
Typed disposition and isolated cutover evidence
```

# Scalability

No semantic limit is imposed on rule history or fixture scope. Add a paginated mandatory requirement at a page boundary to verify population checks.

# Determinism

Pin edition, cutoff and synthetic facts; repeat with reversed input order and replayed notifications.

# Resource safety

Use disposable stores, controlled interruption and scoped evidence. Never alter actual Book configuration or source records.

# Errors

Record Pass, Failed, Blocked and NotRun distinctly. A passing legacy check with missing evidence does not imply a qualified pass.

# Serialization

Retain synthetic exact Money, ID revisions, expected outcomes, actual outcomes and evidence coverage in versioned fixture results.

# Testing

## Handoff qualification

ACC106-01: equally ranked overlapping rules return Conflict with both IDs in either load order, without financial effects.

Pinned owner: `rust/crates/domains/accounting/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` passed 32 Ledger Core, 20 Ledger Services and 461 Accounting library tests. These do not execute the cases below.

## ACC106-01

**Conflicting applicability | NotRun.** Two admitted rules overlap on the same Book, purpose, priority and cutoff. Reversing file load order must produce the same Conflict with both rule IDs. No automatic financial action.

## ACC106-02

**Basis and timing | NotRun.** A qualified USD 120 January service invoice is paid in February. Under the fixture accrual basis, recognition is in January; the approved cash-basis view reflects the independently verified February outflow. Neither changes the other view or leaks personal Book transactions.

## ACC106-03

**Same amount, different meaning | NotRun.** Provide a USD 500 owner contribution and USD 500 qualified earned fee with distinct origins. Classify only the fee as income. Repeat with missing owner evidence; return pending for that line, not revenue.

## ACC106-04

**Zero versus missing | NotRun.** One admitted value is USD 0. Another is absent. The first remains a measured zero; the second stays unresolved. Reject combining USD and EUR measurements without a qualified conversion cut.

## ACC106-05

**Gross versus net | NotRun.** Two eligible-looking gross positions of USD 100 and USD 80 without explicit offsetting evidence stay presented gross on the qualified cut. Preserve both references when later approved policy permits a USD 20 net display.

## ACC106-06

**Original recognition replay | NotRun.** Replay the same qualified compensation or obligation twice using the same scope, fact revision and effect identity. Recover the original result; a conflicting amount produces a conflict, not a second charge.

## ACC106-07

**Edition lookup | NotRun.** A known catalog label is present, but no approved edition covers this entity, date and purpose. Return PendingConfiguration. On later approved activation, earlier decisions replay under the old pinned edition.

## ACC106-08

**Incomplete assessment | NotRun.** Two mandatory requirements are expected and only one has qualified evidence. Output one verified result, one NotEvaluated and overall Incomplete, even if the legacy API reports two passes. A second receipt with the wrong Book still does not complete the missing result.

## ACC106-09

**Interrupted replacement | NotRun.** Stop after staging successor configuration but before activation. Prior approved edition stays active. Replay with stale expected revision is blocked; when the authorized revision is atomically activated, preserve both historical edition audit trails.

# share_classes.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Classes of shares, issues and buybacks.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every issue and buyback | `what_the_shares_raised_is_added_up_to_the_last_issue` |

**Contract:** TRUST8-076 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/share_classes.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep stable class ID, editioned rights and effective date; display rename cannot alter existing issued rights silently.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ShareClassVersionConflict retains old class revision. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-076-A1

Rename and alter voting ratio in one unapproved change: historical class remains interpretable and writer refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Share class summary verifies exact holder linkage

### Ownership

This file owns class summary membership and register coverage.

### Does not own

This file does not own issuing units, grants or fund transfers.

### Invariants

Legacy totals class counters; qualified views verify each issuer/class/holder relationship under exact authorized register revision. Equal counts and totals cannot detect crossed allocation. Preserve old associations and block candidate cutover on mismatch.

### Integration

~~~text
Authorized class register
   ↓
Share class summary verifies exact holder linkage
   ↓
Equity readers and migration review
~~~

### Scalability

Page exact allocated relationships.

### Determinism

Pin issuer/class/holder IDs and cut.

### Resource safety

Expose discrepancies only to authorized review.

### Errors

HolderLinkMismatch, ClassCutIncomplete.

### Serialization

Register cut, class/holder IDs and exact units.

### Testing

**Proposed; NotRun.** Two 100-unit registers with 20 units crossed fail qualification and keep authoritative predecessor.

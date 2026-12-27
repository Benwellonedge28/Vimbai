# accounting_book.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A pay run is opened in the currency of the Book. When the Book's settings cannot be read the request fails; until 2026-12-27 it went on in dollars.

**Contract:** TRUST8-001 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs). Pinned source sampled (09bc62ee8fff69ce25750a80a6c88f6a8604e97a). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Resolve accounting operation under exact qualified Book and tenant, and delegate interpretation to Accounting.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingBookUnavailable yields no proxy broad read or posting. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-001-A1

Same label in another tenant has zero effect or disclosure. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Protected journal endpoint verifies owner result on replay

### Ownership

This file owns API-level submission/result mapping for a single protected posting.

### Does not own

This file does not own defining financial meaning, core journal validation, or minting a ledger receipt.

### Invariants

Keep protected post entry point and limits. A qualified API result reports committed only on Ledger Services-bound receipt for the exact Book, operation and intent revision. Fake-owner documentation and tests stay inert. A previous accepted transport call with missing owner response stays unresolved. Repaired display cannot repeat submission.

### Integration

~~~text
Approved scoped journal request and owner posting receipt
   ↓
Protected journal endpoint verifies owner result on replay
   ↓
API response and Accounting application clients
~~~

### Scalability

Bound request size and wait per configured policy; review durable receipts by exact identity instead of scanning recent writes.

### Determinism

Use original operation identity and exact scoped revision; mismatched reply is not silently attached.

### Resource safety

Use safe Rust and authorized read-after-write; mask out-of-scope receipt existence.

### Errors

PostingUnverified, ReceiptScopeMismatch, OperationIntentChanged.

### Serialization

Original operation and journal IDs, typed outcome and independently verified receipt link.

### Testing

**Proposed; NotRun.** A benign fake applies once and loses reply. Lookup yields original receipt and a count of one; subsequent authorized repeated call cannot add effect.

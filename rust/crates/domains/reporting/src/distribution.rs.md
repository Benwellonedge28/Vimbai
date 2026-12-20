# distribution.rs design contract

**Contract:** TRUST7-071 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/distribution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage exact authorized recipient/report edition and recheck immediately before release. Rendering is not delivery.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportRecipientStale withholds access and dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-071-A1

Revoke after rendering and observe no release despite existing draft. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Freeze audience and verify transport outcome

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1d06607a1d1dadfcc2aed94b216de9d8c474913c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns delivery plan; approved transport provides independent receipts.

**Typed input and preconditions:** Scoped report revision and digest, approved frozen recipient set, DispatchId per recipient, attempt and provider evidence.

**Required result:** Keep planned, submitted, accepted, delivered and unknown states distinct. Update by append-only matched outcome; acceptance for queueing is not delivery. Dispatch identity is bound to exact recipient and artifact.

**Failure/no-effect boundary:** Unknown requires lookup by original DispatchId; never redispatch under new ID or route to a modified recipient list. Inactive or unapproved scopes enqueue none.

**Acceptance cases (NotRun):**

- B104-21-A: Provider accepts for delivery without proving completion: Accepted, not Delivered.
- B104-21-B: Late duplicate matched receipt does not add terminal effect; evidence bound to another artifact cannot mutate earlier history.


## Per-recipient distribution completion

### Ownership

Reporting owns a frozen report edition/audience and its aggregate delivery projection.

### Does not own

It does not own transport success, recipient processing or approval of another report edition.

### Invariants

The legacy distributor records a sent log with a recipient list. Retain that response without treating it as delivery evidence. A qualified edition tracks each approved recipient and channel separately. A queued receipt qualifies only Accepted; a scoped transport delivery receipt can qualify Delivered. None establishes recipient processing. A revoked recipient is recorded as Withheld, never silently removed from the original denominator. Report partial completion when only a subset qualifies; an edition with no eligible or no attempted recipients cannot display all delivered.

### Integration

~~~text
Approved report edition + frozen audience
   ↓
Reporting per-recipient ledger of distribution evidence
   ↓
Qualified reporting view and transport reconciliation
~~~

### Scalability

Process bounded ordered pages against one audience snapshot; missing pages leave completion unknown.

### Determinism

Use the edition ID, exact artifact ref, recipient ID, channel and original dispatch ID as the match scope. Delivery IDs have one logical recipient and artifact.

### Resource safety

Use safe Rust, minimum recipient references and current recipient checks immediately before disclosure; no recipient contents in aggregate metrics.

### Errors

AudienceChanged prevents a new recipient from inheriting approval; RecipientWithheld, TransportOutcomeUnknown and EvidenceMismatch do not create an extra send.

### Serialization

Carry edition/audience revision and per-recipient terminal disposition, separately counting delivered, accepted only, withheld, failed and unknown. Keep distinct transport and receiver proof kinds.

### Testing

**Proposed; NotRun.** Three approved recipients: two have qualified deliveries and one has provider acceptance only. Display 2 delivered of 3 planned. If the third is revoked before sending, show it withheld, not 3 of 3 or all delivered. No duplicate send after a lost acknowledgement.

# notifications.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Notifications of a person.

| Rule | Where it is tested |
| --- | --- |
| Marking all as read marks every one, not the newest 1,000 | `everything_in_an_inbox_is_counted_and_marked_read` |
| The count of unread is of the whole inbox | Not tested past 1,000; it reads with the same function |

**Contract:** TRUST6-127 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/notifications/src/notifications.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Generate qualified notification intent using stable source event, eligible recipient and channel preferences.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NotificationPreferenceDenied withholds body/disclosure. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-127-A1

Disabled preference leaves underlying event recorded and body unmaterialized. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Independent inbox and provider evidence

### Ownership

Notifications owns a scoped notification intent, its inbox materialization and recipient read state.

### Does not own

It does not own alert remediation, approval completion, report publication, or proof a human read an externally delivered message.

### Invariants

Current mark-read records an inbox state change for the held notification. In the qualified route, inbox read applies only to its current authorized recipient and exact item revision, and does not qualify external delivery. Preferences govern channel selection for the intended recipient; a re-evaluation after preference or access changes must not create a second notification intent or reroute to a new unapproved channel.

### Integration

~~~text
Owned event revision and authorized recipient preferences
   ↓
Notifications intent, channel and inbox evidence
   ↓
Authorized inbox and optional provider evidence
~~~

### Scalability

Page inbox state independently of per-channel attempts. An incomplete page may not make all items read.

### Determinism

Bind original source event ID, revision, subject and notification intent; each channel has separate attempt lineage.

### Resource safety

Use safe Rust and scoped/redacted diagnostics, and recheck access before any retried disclosure.

### Errors

AudienceRevoked or ChannelNotAuthorized refuses new delivery; InboxRead is never ProviderDelivered.

### Serialization

Separate intent ID, source revision, audience decision, inbox materialized/read state and per-channel delivery state. Keep recorded recipient reference scoped.

### Testing

**Proposed; NotRun.** Read an authorized inbox item with no external provider receipt; the item is read, the provider state remains unknown, and the linked alert is not resolved. A later role revocation does not allow an offline retry to disclose the old payload.

<!-- Recurrence / recurrence detection; planned design only, no implementation claimed. -->

# Ownership

This file owns the recurrence detection contract for Alerts `recurrence`. The planned target `src/recurrence/recurrence_detection.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 921.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For recurrence detection, record the occurrences fact with effective scope and source edition. A request or transport result cannot advance independent business state. Emit only scoped read models or retained evidence. Evidence is not authority to contact anyone, trigger a workflow or perform a business action.

# Integration

~~~text
authorized responder and immutable alert revision
   ↓
Recurrence / recurrence detection
   ↓
scoped follow-up and owning remediation service
~~~

# Scalability

No semantic limit is imposed on eligible recurrence detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/recurrence/recurrence_detection.rs, use an isolated fixture for this contract: For recurrence detection, record the occurrences fact with effective scope and source edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.


## Archived owner-local contract (retained; proposed, NotRun)

### Ownership

This file owns recurrence detection for Alerts.

### Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

### Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 921 specifies src/recurrence/recurrence_detection.rs.

Required behavior: Use event identity and qualified chronology to determine genuine recurrence.

### Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
recurrence detection for Alerts
   ↓
authorised alert participant or Notifications
```

### Scalability

No semantic limit is imposed on retained history, recipient, invitation or occurrence counts. Use stable pagination, explicit budgets and typed partial outcomes.

### Determinism

Freeze scope, evidence cut, version and ordering. Replays deduplicate by logical identity without changing qualification.

### Resource safety

Safe Rust only. Bound payload/working memory, accounts and queues. Cancellation preserves durable outcomes and minimum authorized evidence.

### Errors

Distinguish invalid scope, expired, unavailable, conflict and unknown outcome. Never leak private links, advice, credentials or unrelated recipients.

### Serialization

Version evidence and bind originating scope, recipient/occurrence and prior revision. Project only allowed fields; do not serialize key or redemption secrets.

### Testing

IN75-11 (NotRun): Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication.


---



##### Revision 75: Recurrence Detection For Alerts

**Planned; NotRun.** `src/recurrence/recurrence_detection.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 921.

Use event identity and qualified chronology to determine genuine recurrence.

Acceptance: IN75-11 (NotRun): Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication.

## Read-side qualification (NotRun)

Current named acceptance: [A02](../../ALERTS-ACCEPTANCE-169.md#a02); historical IN75-11 retained above. The fixture only handles inert record descriptions, does not evaluate or dispatch actions, and cannot grant authority or establish a business outcome. Two synthetic records have identical display amounts but distinct observation IDs, while one is a duplicate of the first. Retain the distinct IDs and annotate the repeated record without implying a new action.

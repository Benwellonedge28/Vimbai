<!-- Recurrence / recurrence policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the recurrence policy contract for Alerts `recurrence`. The planned target `src/recurrence/recurrence_policy.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 919.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For recurrence policy, record the occurrences fact with effective scope and source edition. A request or transport result cannot advance independent business state. Emit only scoped read models or retained evidence. Evidence is not authority to contact anyone, trigger a workflow or perform a business action.

# Integration

~~~text
authorized responder and immutable alert revision
   ↓
Recurrence / recurrence policy
   ↓
scoped follow-up and owning remediation service
~~~

# Scalability

No semantic limit is imposed on eligible recurrence policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/recurrence/recurrence_policy.rs, use an isolated fixture for this contract: For recurrence policy, record the occurrences fact with effective scope and source edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.


## Archived owner-local contract (retained; proposed, NotRun)

### Ownership

This file owns recurrence policy for Alerts.

### Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

### Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 919 specifies src/recurrence/recurrence_policy.rs.

Required behavior: Distinguish continuing, repeat, resolved-then-returned and real independent events under qualified observation.

### Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
recurrence policy for Alerts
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

IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.


---



##### Revision 75: Recurrence Policy For Alerts

**Planned; NotRun.** `src/recurrence/recurrence_policy.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 919.

Distinguish continuing, repeat, resolved-then-returned and real independent events under qualified observation.

Acceptance: IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.

## Read-side qualification (NotRun)

Current named acceptance: [A02](../../ALERTS-ACCEPTANCE-169.md#a02); historical IN75-13 retained above. The fixture only handles inert record descriptions, does not evaluate or dispatch actions, and cannot grant authority or establish a business outcome. A synthetic continuing observation and a distinct observation after a recorded clearance are separate catalogue entries, both with their original evidence editions. No rules are executed.

<!-- Future notice does not end employment; planned design only, no implementation claimed. -->

# Ownership

This file owns reflect active versus exited status only with qualified effective evidence.

# Does not own

This file does not own revoking access or settling pay.

# Invariants

Future resignation acknowledgment leaves status active until independently confirmed exit.

# Integration

~~~text
Worker status history and effective separation evidence
   ↓
Future notice does not end employment
   ↓
Workforce read model
~~~

# Scalability

Page current status under role scope.

# Determinism

Compare exact effective instant and case version.

# Resource safety

No automatic active-grant change.

# Errors

ExitUnverified, ScopeDenied.

# Serialization

Keep current status and future notice distinct.

# Testing

**Proposed; NotRun.** Acknowledgment before effective date leaves active state unchanged.

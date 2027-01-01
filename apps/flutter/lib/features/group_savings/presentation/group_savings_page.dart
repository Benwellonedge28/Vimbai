// Family & community savings groups (mukando-style round): groups,
// members, per-cycle contributions and payout schedules. Backed by
// family-community-group-service, scoped to the active Book.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';

import 'package:vimbai_mobile_client/features/group_savings/data/group_savings_service.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

class GroupSavingsPage extends StatefulWidget {
  const GroupSavingsPage({super.key});

  @override
  State<GroupSavingsPage> createState() => _GroupSavingsPageState();
}

class _GroupSavingsPageState extends State<GroupSavingsPage> {
  final GroupSavingsService _gs = GroupSavingsService.instance;

  List<Map<String, dynamic>> _groups = [];
  bool _loading = true;

  /// Held as the exception itself so the reason can be shown without the 'Exception: ' wrapper, and so a failed read
  /// is never mistaken for an empty list.
  Object? _error;

  @override
  void initState() {
    super.initState();
    _reload();
  }

  Future<void> _reload() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final groups = await _gs.listGroups();
      if (mounted) setState(() => _groups = groups);
    } catch (e) {
      if (mounted) setState(() => _error = e);
    }
    if (mounted) setState(() => _loading = false);
  }

  void _toast(String msg) =>
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(msg)));

  Future<void> _createGroup() async {
    final name = TextEditingController();
    final desc = TextEditingController();
    final amt = TextEditingController();
    String freq = 'monthly';
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setD) => AlertDialog(
          title: Text(context.say('New savings group')),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(
                controller: name,
                decoration: InputDecoration(
                  labelText: context.say('Group name'),
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: desc,
                decoration: InputDecoration(
                  labelText: context.say('Description (optional)'),
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: amt,
                keyboardType: TextInputType.number,
                decoration: InputDecoration(
                  labelText: context.say('Contribution amount'),
                ),
              ),
              const SizedBox(height: 8),
              DropdownButton<String>(
                value: freq,
                isExpanded: true,
                items: [
                  DropdownMenuItem(
                    value: 'weekly',
                    child: Text(context.say('Weekly')),
                  ),
                  DropdownMenuItem(
                    value: 'biweekly',
                    child: Text(context.say('Every 2 weeks')),
                  ),
                  DropdownMenuItem(
                    value: 'monthly',
                    child: Text(context.say('Monthly')),
                  ),
                ],
                onChanged: (v) => setD(() => freq = v ?? freq),
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: Text(context.say('Cancel')),
            ),
            ElevatedButton(
              onPressed: () => Navigator.pop(ctx, true),
              child: Text(context.say('Create')),
            ),
          ],
        ),
      ),
    );
    if (ok != true) return;
    final amount = ExactAmount.tryParse(amt.text.trim());
    if (name.text.trim().isEmpty ||
        amount == null ||
        amount.isNegative ||
        amount.isZero) {
      _toast(
        context.say('Enter a group name and a positive contribution amount'),
      );
      return;
    }
    try {
      await _gs.createGroup(
        name: name.text.trim(),
        description: desc.text.trim(),
        contributionFrequency: freq,
        contributionAmount: amount,
      );
      _toast(context.say('Group created'));
      _reload();
    } catch (e) {
      _toast(
        context.sayWith('The group was not created: {reason}', {
          'reason': (CouldNotRead.reasonOf(e)).toString(),
        }),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(context.say('Group savings'))),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _createGroup,
        icon: const Icon(Icons.add),
        label: Text(context.say('New group')),
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : RefreshIndicator(
              onRefresh: _reload,
              child: _error != null
                  ? CouldNotRead(
                      what: context.say('Your savings groups'),
                      error: _error,
                      onRetry: _reload,
                    )
                  : _groups.isEmpty
                  ? ListView(
                      padding: const EdgeInsets.all(24),
                      children: [
                        Icon(Icons.groups_outlined, size: 48),
                        SizedBox(height: 12),
                        Text(
                          context.say(
                            'No savings groups yet. Create your first group to start tracking contributions, cycles and payouts.',
                          ),
                          textAlign: TextAlign.center,
                        ),
                      ],
                    )
                  : ListView.builder(
                      padding: const EdgeInsets.all(12),
                      itemCount: _groups.length,
                      itemBuilder: (ctx, i) {
                        final g = _groups[i];
                        return Card(
                          child: ListTile(
                            leading: const Icon(Icons.groups),
                            title: Text('${g['name']}'),
                            subtitle: Text(
                              context.sayWith(
                                'Cycle {currentcycle} - pool {totalpool} - {membercount} members - {contributionfrequency}',
                                {
                                  'currentcycle': (g['current_cycle'])
                                      .toString(),
                                  'totalpool': (g['total_pool']).toString(),
                                  'membercount': (g['member_count']).toString(),
                                  'contributionfrequency': context.say(
                                    (g['contribution_frequency']).toString(),
                                  ),
                                },
                              ),
                            ),
                            trailing: const Icon(Icons.chevron_right),
                            onTap: () => Navigator.of(context)
                                .push(
                                  MaterialPageRoute(
                                    builder: (ctx) =>
                                        GroupDetailPage(groupId: '${g['id']}'),
                                  ),
                                )
                                .then((_) => _reload()),
                          ),
                        );
                      },
                    ),
            ),
    );
  }
}

class GroupDetailPage extends StatefulWidget {
  final String groupId;
  const GroupDetailPage({super.key, required this.groupId});

  @override
  State<GroupDetailPage> createState() => _GroupDetailPageState();
}

class _GroupDetailPageState extends State<GroupDetailPage>
    with SingleTickerProviderStateMixin {
  final GroupSavingsService _gs = GroupSavingsService.instance;
  late final TabController _tabs = TabController(length: 3, vsync: this);
  Map<String, dynamic>? _group;
  List<Map<String, dynamic>> _members = [];
  List<Map<String, dynamic>> _contributions = [];
  List<Map<String, dynamic>> _payouts = [];
  Object? _error;

  @override
  void initState() {
    super.initState();
    _reload();
  }

  @override
  void dispose() {
    _tabs.dispose();
    super.dispose();
  }

  Future<void> _reload() async {
    try {
      final g = await _gs.getGroup(widget.groupId);
      final ms = await _gs.listMembers(widget.groupId);
      final cs = await _gs.listContributions(widget.groupId);
      final ps = await _gs.listPayouts(widget.groupId);
      if (mounted) {
        setState(() {
          _group = g;
          _members = ms;
          _contributions = cs;
          _payouts = ps;
          _error = null;
        });
      }
    } catch (e) {
      if (mounted) setState(() => _error = e);
    }
  }

  void _toast(String msg) =>
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(msg)));

  Future<void> _addMember() async {
    final name = TextEditingController();
    final phone = TextEditingController();
    final amt = TextEditingController();
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('Add member')),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: name,
              decoration: InputDecoration(
                labelText: context.say('Member name'),
              ),
            ),
            const SizedBox(height: 8),
            TextField(
              controller: phone,
              decoration: InputDecoration(
                labelText: context.say('Phone (optional)'),
              ),
            ),
            const SizedBox(height: 8),
            TextField(
              controller: amt,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: context.say('Contribution amount (optional)'),
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(context.say('Cancel')),
          ),
          ElevatedButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(context.say('Add')),
          ),
        ],
      ),
    );
    if (ok != true) return;
    if (name.text.trim().isEmpty) {
      _toast(context.say('Enter a member name'));
      return;
    }
    // left empty is no contribution agreed; anything else has to be a figure
    final typed = amt.text.trim();
    final amount = typed.isEmpty
        ? ExactAmount.zero
        : ExactAmount.tryParse(typed);
    if (amount == null || amount.isNegative) {
      _toast(
        context.say('The contribution is not an amount. Nobody was added.'),
      );
      return;
    }
    try {
      await _gs.addMember(
        widget.groupId,
        name: name.text.trim(),
        phone: phone.text.trim(),
        contributionAmount: amount,
      );
      _toast(context.say('Member added'));
      _reload();
    } catch (e) {
      _toast(
        context.sayWith('That member was not added: {reason}', {
          'reason': (CouldNotRead.reasonOf(e)).toString(),
        }),
      );
    }
  }

  Future<void> _recordContribution() async {
    if (_members.isEmpty) {
      _toast(context.say('Add members first'));
      return;
    }
    String? memberId = '${_members.first['id']}';
    final amt = TextEditingController();
    final notes = TextEditingController();
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setD) => AlertDialog(
          title: Text(context.say('Record contribution')),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              DropdownButton<String>(
                value: memberId,
                isExpanded: true,
                items: _members
                    .map(
                      (m) => DropdownMenuItem(
                        value: '${m['id']}',
                        child: Text('${m['name']}'),
                      ),
                    )
                    .toList(),
                onChanged: (v) => setD(() => memberId = v),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: amt,
                keyboardType: TextInputType.number,
                decoration: InputDecoration(labelText: context.say('Amount')),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: notes,
                decoration: InputDecoration(
                  labelText: context.say('Notes (optional)'),
                ),
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: Text(context.say('Cancel')),
            ),
            ElevatedButton(
              onPressed: () => Navigator.pop(ctx, true),
              child: Text(context.say('Record')),
            ),
          ],
        ),
      ),
    );
    if (ok != true) return;
    final amount = ExactAmount.tryParse(amt.text.trim());
    final mid = memberId;
    if (amount == null || amount.isNegative || amount.isZero || mid == null) {
      _toast(context.say('Enter a positive amount'));
      return;
    }
    try {
      await _gs.contribute(
        widget.groupId,
        memberId: mid,
        amount: amount,
        notes: notes.text.trim(),
      );
      _toast(context.say('Contribution recorded'));
      _reload();
    } catch (e) {
      _toast(
        context.sayWith('That contribution was not recorded: {reason}', {
          'reason': (CouldNotRead.reasonOf(e)).toString(),
        }),
      );
    }
  }

  Future<void> _advanceCycle() async {
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('Advance cycle?')),
        content: Text(
          context.sayWith(
            'Move "{name}" from cycle {currentcycle} to cycle {nextcycle}? New contributions will count toward the new cycle.',
            {
              'name': (_group?['name']).toString(),
              'currentcycle': (_group?['current_cycle']).toString(),
              'nextcycle':
                  ((int.tryParse('${_group?['current_cycle']}') ?? 1) + 1)
                      .toString(),
            },
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(context.say('Cancel')),
          ),
          ElevatedButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(context.say('Advance')),
          ),
        ],
      ),
    );
    if (ok != true) return;
    try {
      final r = await _gs.advanceCycle(widget.groupId);
      _toast(
        context.sayWith('Now in cycle {currentcycle}', {
          'currentcycle': (r['current_cycle']).toString(),
        }),
      );
      _reload();
    } catch (e) {
      _toast(
        context.sayWith('That payout was not made: {reason}', {
          'reason': (CouldNotRead.reasonOf(e)).toString(),
        }),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final g = _group;
    return Scaffold(
      appBar: AppBar(title: Text(g == null ? 'Group' : '${g['name']}')),
      floatingActionButton: AnimatedBuilder(
        animation: _tabs,
        builder: (ctx, _) => _tabs.index == 0
            ? FloatingActionButton.extended(
                onPressed: _addMember,
                icon: const Icon(Icons.person_add),
                label: Text(context.say('Member')),
              )
            : _tabs.index == 1
            ? FloatingActionButton.extended(
                onPressed: _recordContribution,
                icon: const Icon(Icons.payments),
                label: Text(context.say('Contribute')),
              )
            : const SizedBox.shrink(),
      ),
      body: _error != null
          ? CouldNotRead(
              what: context.say('This savings group'),
              error: _error,
              onRetry: _reload,
            )
          : g == null
          ? const Center(child: CircularProgressIndicator())
          : Column(
              children: [
                Card(
                  margin: const EdgeInsets.all(12),
                  child: Padding(
                    padding: const EdgeInsets.all(12),
                    child: Row(
                      children: [
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                context.sayWith('Cycle {currentcycle}', {
                                  'currentcycle': (g['current_cycle'])
                                      .toString(),
                                }),
                                style: theme.textTheme.titleMedium,
                              ),
                              Text(
                                context.sayWith(
                                  'Pool: {totalpool} - {membercount} members',
                                  {
                                    'totalpool': (g['total_pool']).toString(),
                                    'membercount': (g['member_count'])
                                        .toString(),
                                  },
                                ),
                                style: theme.textTheme.bodySmall,
                              ),
                            ],
                          ),
                        ),
                        ElevatedButton.icon(
                          onPressed: _advanceCycle,
                          icon: const Icon(Icons.skip_next),
                          label: Text(context.say('Advance cycle')),
                        ),
                      ],
                    ),
                  ),
                ),
                Expanded(
                  child: Column(
                    children: [
                      TabBar(
                        controller: _tabs,
                        tabs: [
                          Tab(
                            icon: Icon(Icons.people_outline),
                            text: context.say('Members'),
                          ),
                          Tab(
                            icon: Icon(Icons.payments_outlined),
                            text: context.say('Contributions'),
                          ),
                          Tab(
                            icon: Icon(Icons.event_outlined),
                            text: context.say('Payouts'),
                          ),
                        ],
                      ),
                      Expanded(
                        child: TabBarView(
                          controller: _tabs,
                          children: [
                            _membersTab(),
                            _contributionsTab(),
                            _payoutsTab(),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
    );
  }

  Widget _membersTab() => RefreshIndicator(
    onRefresh: _reload,
    child: ListView.builder(
      itemCount: _members.length,
      itemBuilder: (ctx, i) {
        final m = _members[i];
        return ListTile(
          leading: const Icon(Icons.person_outline),
          title: Text('${m['name']}'),
          subtitle: Text(
            context.sayWith('contribution: {contributionamount}{phone}', {
              'contributionamount': (m['contribution_amount']).toString(),
              'phone':
                  (m['phone'].toString().isNotEmpty ? ' - ${m['phone']}' : '')
                      .toString(),
            }),
          ),
        );
      },
    ),
  );

  Widget _contributionsTab() => RefreshIndicator(
    onRefresh: _reload,
    child: ListView.builder(
      itemCount: _contributions.length,
      itemBuilder: (ctx, i) {
        final c = _contributions[i];
        final member = _members
            .where((m) => '${m['id']}' == '${c['member_id']}')
            .map((m) => '${m['name']}')
            .followedBy(const ['member'])
            .first;
        return ListTile(
          leading: const Icon(Icons.payments),
          title: Text('$member - ${c['amount']}'),
          subtitle: Text(
            context.sayWith('cycle {cyclenumber}{notes}', {
              'cyclenumber': (c['cycle_number']).toString(),
              'notes':
                  (c['notes'].toString().isNotEmpty ? ' - ${c['notes']}' : '')
                      .toString(),
            }),
          ),
        );
      },
    ),
  );

  Widget _payoutsTab() => RefreshIndicator(
    onRefresh: _reload,
    child: ListView.builder(
      itemCount: _payouts.length,
      itemBuilder: (ctx, i) {
        final p = _payouts[i];
        return ListTile(
          leading: const Icon(Icons.event_outlined),
          title: Text(
            context.sayWith('{payoutamount} - cycle {cyclenumber}', {
              'payoutamount': (p['payout_amount']).toString(),
              'cyclenumber': (p['cycle_number']).toString(),
            }),
          ),
          subtitle: Text('${p['status']}'),
        );
      },
    ),
  );
}

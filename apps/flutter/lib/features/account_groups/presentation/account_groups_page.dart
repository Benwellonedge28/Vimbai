// The groups of a Book's accounts.
//
// A person makes a group, puts it under another if they want, and puts accounts in it. Each group shows its total on the Book's day.
// Nothing is grouped until a person groups it.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/account_groups/data/account_groups.dart';

class AccountGroupsPage extends StatefulWidget {
  const AccountGroupsPage({super.key, this.service});

  final AccountGroupsService? service;

  @override
  State<AccountGroupsPage> createState() => _AccountGroupsPageState();
}

class _AccountGroupsPageState extends State<AccountGroupsPage> {
  late final AccountGroupsService _service =
      widget.service ?? AccountGroupsService.instance;
  final TextEditingController _code = TextEditingController();
  final TextEditingController _name = TextEditingController();

  GroupsOnDay? _held;
  String? _parent;
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(() async {});
  }

  @override
  void dispose() {
    _code.dispose();
    _name.dispose();
    super.dispose();
  }

  Future<void> _do(Future<void> Function() act) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      await act();
      final held = await _service.read();
      if (!mounted) return;
      setState(() {
        _held = held;
        _busy = false;
      });
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _trouble = CouldNotRead.reasonOf(failure);
        _busy = false;
      });
    }
  }

  Future<void> _chooseGroupFor(String account) async {
    final held = _held;
    if (held == null || held.groups.isEmpty) return;
    final chosen = await showDialog<String>(
      context: context,
      builder: (context) => SimpleDialog(
        title: Text('Put $account in'),
        children: [
          for (final one in held.groups)
            SimpleDialogOption(
              onPressed: () => Navigator.pop(context, one.code),
              child: Text('${one.code} ${one.name}'),
            ),
        ],
      ),
    );
    if (chosen != null) await _do(() => _service.place(account, chosen));
  }

  List<Widget> _tree(GroupsOnDay held, String? parent, int depth) => [
    for (final one in held.under(parent)) ...[
      ListTile(
        contentPadding: EdgeInsets.only(left: 16.0 * depth),
        title: Text('${one.code} ${one.name}'),
        subtitle: Text(
          one.accounts.isEmpty
              ? 'Total ${one.net}'
              : 'Total ${one.net}. Accounts: ${one.accounts.join(', ')}',
        ),
        trailing: IconButton(
          tooltip: 'Remove ${one.name}',
          icon: const Icon(Icons.close),
          onPressed: _busy ? null : () => _do(() => _service.remove(one.key)),
        ),
      ),
      ..._tree(held, one.code, depth + 1),
    ],
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    return Scaffold(
      appBar: AppBar(title: const Text('Groups of accounts')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text(
            'Group your accounts the way you want to read them, such as Current assets under Assets.',
          ),
          const SizedBox(height: 12),
          if (_trouble != null) ...[
            Text(_trouble!, style: TextStyle(color: theme.colorScheme.error)),
            const SizedBox(height: 12),
          ],
          if (_busy) const LinearProgressIndicator(),
          if (held != null && held.groups.isEmpty) Text(held.note),
          if (held != null) ..._tree(held, null, 0),
          if (held != null && held.ungrouped.isNotEmpty) ...[
            const Divider(height: 32),
            Text('In no group', style: theme.textTheme.titleSmall),
            for (final one in held.ungrouped)
              ListTile(
                contentPadding: EdgeInsets.zero,
                title: Text('${one.number} ${one.name}'),
                onTap: _busy || held.groups.isEmpty
                    ? null
                    : () => _chooseGroupFor(one.number),
              ),
          ],
          const Divider(height: 32),
          Text('Make a group', style: theme.textTheme.titleSmall),
          TextField(
            controller: _code,
            decoration: const InputDecoration(labelText: 'Code, such as 1100'),
          ),
          TextField(
            controller: _name,
            decoration: const InputDecoration(
              labelText: 'Name, such as Current assets',
            ),
          ),
          DropdownButton<String?>(
            isExpanded: true,
            hint: const Text('Under no other group'),
            value: _parent,
            items: [
              const DropdownMenuItem<String?>(
                value: null,
                child: Text('Under no other group'),
              ),
              for (final one in held?.groups ?? const <AccountGroup>[])
                DropdownMenuItem<String?>(
                  value: one.code,
                  child: Text('Under ${one.code} ${one.name}'),
                ),
            ],
            onChanged: _busy
                ? null
                : (chosen) => setState(() => _parent = chosen),
          ),
          FilledButton(
            onPressed: _busy
                ? null
                : () => _do(() async {
                    await _service.make(
                      _code.text.trim(),
                      _name.text.trim(),
                      parentCode: _parent,
                    );
                    _code.clear();
                    _name.clear();
                  }),
            child: const Text('Make the group'),
          ),
        ],
      ),
    );
  }
}

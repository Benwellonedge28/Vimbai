// The groups of a Book's accounts.
//
// A person makes a group, puts it under another if they want, and puts accounts in it. Each group shows its total on the Book's day.
// Nothing is grouped until a person groups it.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/account_groups/data/account_groups.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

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
        title: Text(
          context.sayWith('Put {account} in', {'account': '${account}'}),
        ),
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
              ? context.sayWith('Total {net}', {'net': '${one.net}'})
              : context.sayWith('Total {net}. Accounts: {accounts}', {
                  'net': '${one.net}',
                  'accounts': one.accounts.join(', '),
                }),
        ),
        trailing: IconButton(
          tooltip: context.sayWith('Remove {name}', {'name': '${one.name}'}),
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
      appBar: AppBar(title: Text(context.say('Groups of accounts'))),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Text(
            context.say(
              'Group your accounts the way you want to read them, such as Current assets under Assets.',
            ),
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
            Text(context.say('In no group'), style: theme.textTheme.titleSmall),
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
          Text(context.say('Make a group'), style: theme.textTheme.titleSmall),
          TextField(
            controller: _code,
            decoration: InputDecoration(
              labelText: context.say('Code, such as 1100'),
            ),
          ),
          TextField(
            controller: _name,
            decoration: InputDecoration(
              labelText: context.say('Name, such as Current assets'),
            ),
          ),
          DropdownButton<String?>(
            isExpanded: true,
            hint: Text(context.say('Under no other group')),
            value: _parent,
            items: [
              DropdownMenuItem<String?>(
                value: null,
                child: Text(context.say('Under no other group')),
              ),
              for (final one in held?.groups ?? const <AccountGroup>[])
                DropdownMenuItem<String?>(
                  value: one.code,
                  child: Text(
                    context.sayWith('Under {code} {name}', {
                      'code': '${one.code}',
                      'name': '${one.name}',
                    }),
                  ),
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
            child: Text(context.say('Make the group')),
          ),
        ],
      ),
    );
  }
}

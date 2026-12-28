import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';
import 'package:vimbai_mobile_client/features/banking/presentation/currency_chooser.dart';

/// Which money the Book keeps, and changing it. Nothing already recorded is changed by it.
class ChangeBookMoneyPage extends StatefulWidget {
  const ChangeBookMoneyPage({super.key, required this.service});

  final CurrencyService service;

  @override
  State<ChangeBookMoneyPage> createState() => _ChangeBookMoneyPageState();
}

class _ChangeBookMoneyPageState extends State<ChangeBookMoneyPage> {
  final _rate = TextEditingController();
  BookMoney? _money;
  List<IsoCurrency> _offered = const [];
  IsoCurrency? _chosen;
  Object? _failure;
  String? _said;
  bool _working = false;

  /// True when the rate says how many of the old money make one of the new.
  bool _turnedRound = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _rate.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() => _failure = null);
    try {
      final money = await widget.service.bookMoney();
      final world = await widget.service.catalogue();
      if (!mounted) return;
      setState(() {
        _money = money;
        _offered = [
          for (final one in world)
            if (one.inUse && one.code != money.code) one,
        ];
      });
    } catch (failure) {
      if (mounted) setState(() => _failure = failure);
    }
  }

  Future<void> _choose() async {
    final chosen = await showModalBottomSheet<IsoCurrency>(
      context: context,
      isScrollControlled: true,
      builder: (context) => CurrencyChooser(offered: _offered),
    );
    if (chosen == null || !mounted) return;
    setState(() {
      _chosen = chosen;
      _said = null;
    });
  }

  Future<void> _change(IsoCurrency to) async {
    final typed = _rate.text.trim();
    // a rate may have more decimal places than an amount of money, and every one of them is sent
    if (typed.isNotEmpty && !RegExp(r'^\d+(\.\d+)?$').hasMatch(typed)) {
      setState(() => _said = '"$typed" does not read as a number.');
      return;
    }
    setState(() {
      _working = true;
      _said = null;
    });
    String said;
    BookMoney? money;
    try {
      money = await widget.service.changeBookMoney(
        to.code,
        rate: typed,
        turnedRound: _turnedRound,
      );
      said =
          'This Book now keeps ${money.code}. Everything recorded before is as it was.';
    } catch (failure) {
      said = CouldNotRead.reasonOf(failure);
    }
    if (!mounted) return;
    setState(() {
      _working = false;
      _said = said;
      if (money != null) {
        _offered = [
          for (final one in _offered)
            if (one.code != money.code) one,
        ];
        _money = money;
        _chosen = null;
        _rate.clear();
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final money = _money;
    return Scaffold(
      appBar: AppBar(title: const Text('Money this Book keeps')),
      body: _failure != null
          ? CouldNotRead(
              what: "the Book's money",
              error: _failure,
              onRetry: _load,
            )
          : money == null
          ? const Center(child: CircularProgressIndicator())
          : ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Text(
                  'This Book keeps ${money.code}.',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
                const SizedBox(height: 8),
                Text(
                  'You can change it at any time. What is already recorded stays exactly as it was '
                  'written, in ${money.code}. Reports show it in the new money at the rate you give.',
                  style: Theme.of(context).textTheme.bodyMedium,
                ),
                const SizedBox(height: 16),
                OutlinedButton(
                  onPressed: _working || _offered.isEmpty ? null : _choose,
                  child: Text(
                    _chosen == null
                        ? 'Choose the new money'
                        : 'New money: ${_chosen!.code}',
                  ),
                ),
                if (_chosen != null) ..._rateAndChange(money, _chosen!),
                if (_said != null) ...[
                  const SizedBox(height: 12),
                  Text(_said!, style: Theme.of(context).textTheme.bodyMedium),
                ],
                if (money.changes.isNotEmpty) ...[
                  const SizedBox(height: 24),
                  Text(
                    'Changes so far',
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                  for (final change in money.changes.reversed)
                    ListTile(
                      contentPadding: EdgeInsets.zero,
                      title: Text('${change.from} to ${change.to}'),
                      subtitle: Text(
                        '1 ${change.from} = ${change.rate} ${change.to}\n${change.day}',
                      ),
                    ),
                ],
              ],
            ),
    );
  }

  List<Widget> _rateAndChange(BookMoney money, IsoCurrency to) {
    final one = _turnedRound ? to.code : money.code;
    final many = _turnedRound ? money.code : to.code;
    return [
      const SizedBox(height: 16),
      TextField(
        controller: _rate,
        keyboardType: const TextInputType.numberWithOptions(decimal: true),
        decoration: InputDecoration(
          labelText: 'How many $many is 1 $one?',
          helperText: 'Needed once the Book has something recorded in it.',
        ),
      ),
      Align(
        alignment: Alignment.centerLeft,
        child: TextButton(
          onPressed: _working
              ? null
              : () => setState(() {
                  _turnedRound = !_turnedRound;
                  _rate.clear();
                }),
          child: Text('Say how many $one is 1 $many instead'),
        ),
      ),
      FilledButton(
        onPressed: _working ? null : () => _change(to),
        child: Text('Keep this Book in ${to.code} from now on'),
      ),
      if (_working)
        const Padding(
          padding: EdgeInsets.only(top: 12),
          child: LinearProgressIndicator(),
        ),
    ];
  }
}

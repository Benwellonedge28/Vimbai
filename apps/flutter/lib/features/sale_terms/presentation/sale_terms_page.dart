// Sales paid over several months: the list, a form for a new one, and one sale with its instalments and its revisions.
//
// Nothing is worked out here. The engine says each instalment's day and amount and whether it is due; the page writes the amounts in
// the app's language with every digit the engine gave, and says plainly that what is due is not what was paid.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/sale_terms/data/sale_terms.dart';

/// The decimal places in an amount the engine wrote, such as 2 for "6000.00".
int _placesIn(String exact) {
  final point = exact.indexOf('.');
  return point < 0 ? 0 : exact.length - point - 1;
}

String _written(BuildContext context, String exact, String currency) =>
    context.amount(exact, currency, places: _placesIn(exact));

class SaleTermsPage extends StatefulWidget {
  const SaleTermsPage({super.key, this.service});

  final SaleTermsService? service;

  @override
  State<SaleTermsPage> createState() => _SaleTermsPageState();
}

class _SaleTermsPageState extends State<SaleTermsPage> {
  late final SaleTermsService _service =
      widget.service ?? SaleTermsService.instance;
  final Map<String, TextEditingController> _fields = {
    for (final key in [
      'number',
      'customer',
      'description',
      'price',
      'currency',
      'instalments',
      'every_months',
      'first_due',
      'governing_law_code',
    ])
      key: TextEditingController(),
  };

  List<SaleTerms> _sales = const [];
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _fields['every_months']!.text = '1';
    _do(() async {});
  }

  @override
  void dispose() {
    for (final one in _fields.values) {
      one.dispose();
    }
    super.dispose();
  }

  Future<void> _do(Future<void> Function() act) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      await act();
      final sales = await _service.all();
      if (!mounted) return;
      setState(() {
        _sales = sales;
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

  Widget _field(String key, String label) => TextField(
    key: Key('sale-$key'),
    controller: _fields[key],
    decoration: InputDecoration(labelText: label),
  );

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(context.say('Sales paid over time'))),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_trouble != null) ...[
            Text(
              _trouble!,
              key: const Key('sale-trouble'),
              style: TextStyle(color: theme.colorScheme.error),
            ),
            const SizedBox(height: 12),
          ],
          if (_busy) const LinearProgressIndicator(),
          if (!_busy && _sales.isEmpty)
            const Text('No sale paid over time yet.'),
          for (final sale in _sales)
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text('${sale.number}: ${sale.description}'),
              subtitle: Text(
                '${sale.customer}, ${_written(context, sale.price, sale.currency)} in ${sale.instalments} instalments',
              ),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => Navigator.of(context).push(
                MaterialPageRoute<void>(
                  builder: (_) =>
                      SalePage(number: sale.number, service: _service),
                ),
              ),
            ),
          const Divider(height: 32),
          Text('A new sale', style: theme.textTheme.titleSmall),
          _field('number', 'Your number for it, such as S-1'),
          _field('customer', 'Who buys'),
          _field('description', 'What is sold'),
          _field('price', 'The price, such as 6000.00'),
          _field('currency', 'Its currency, such as USD'),
          _field('instalments', 'How many instalments'),
          _field('every_months', 'How many months apart'),
          _field('first_due', 'The first one is due on, such as 2027-01-31'),
          _field(
            'governing_law_code',
            'Whose law governs it, by two letters, if the sale says',
          ),
          const SizedBox(height: 12),
          FilledButton(
            key: const Key('sale-record'),
            onPressed: _busy
                ? null
                : () => _do(
                    () => _service.state({
                      for (final entry in _fields.entries)
                        entry.key: entry.value.text,
                    }),
                  ),
            child: const Text('Record the terms'),
          ),
        ],
      ),
    );
  }
}

/// One sale: what falls due when, under the terms that govern the day, and every revision of them.
class SalePage extends StatefulWidget {
  const SalePage({super.key, required this.number, this.service});

  final String number;
  final SaleTermsService? service;

  @override
  State<SalePage> createState() => _SalePageState();
}

class _SalePageState extends State<SalePage> {
  late final SaleTermsService _service =
      widget.service ?? SaleTermsService.instance;
  final TextEditingController _price = TextEditingController();
  final TextEditingController _instalments = TextEditingController();
  final TextEditingController _from = TextEditingController();
  final TextEditingController _firstDue = TextEditingController();
  String _reshape = 'spread';

  SaleOnDay? _held;
  String? _trouble;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(() async {});
  }

  @override
  void dispose() {
    _price.dispose();
    _instalments.dispose();
    _from.dispose();
    _firstDue.dispose();
    super.dispose();
  }

  Future<void> _do(Future<void> Function() act) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      await act();
      final held = await _service.one(widget.number);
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

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    final terms = held?.terms;
    return Scaffold(
      appBar: AppBar(title: Text(widget.number)),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_trouble != null) ...[
            Text(
              _trouble!,
              key: const Key('sale-trouble'),
              style: TextStyle(color: theme.colorScheme.error),
            ),
            const SizedBox(height: 12),
          ],
          if (_busy) const LinearProgressIndicator(),
          if (held != null && terms == null) Text(held.note),
          if (held != null && terms != null) ...[
            Text(
              '${terms.description}, sold to ${terms.customer} for ${_written(context, terms.price, terms.currency)}',
              style: theme.textTheme.titleMedium,
            ),
            Text(
              'Revision ${terms.revision}, from ${terms.from}'
              '${switch (terms.reshape) {
                'catch_up' => ', caught up in the next instalment',
                'spread' => ', the difference spread over the rest',
                'new_plan' => ', the rest under a new plan',
                _ => '',
              }}'
              '${terms.governingLaw == null ? '' : '. Governed by the law of ${terms.governingLaw}'}',
            ),
            const SizedBox(height: 12),
            for (final one in held.schedule)
              ListTile(
                key: Key('instalment-${one.number}'),
                dense: true,
                contentPadding: EdgeInsets.zero,
                leading: Icon(
                  one.isDue ? Icons.event_available : Icons.event_outlined,
                ),
                title: Text(_written(context, one.amount, terms.currency)),
                subtitle: Text(
                  one.isDue ? 'Due on ${one.due}' : 'Falls due on ${one.due}',
                ),
              ),
            if (held.dueSoFar != null)
              Text(
                'Due so far: ${_written(context, held.dueSoFar!, terms.currency)}. Still to fall due: ${_written(context, held.stillToFallDue ?? '0', terms.currency)}.',
                key: const Key('sale-due-so-far'),
              ),
            Text(held.note, style: theme.textTheme.bodySmall),
            const Divider(height: 32),
            Text(
              'Change the terms from a day',
              style: theme.textTheme.titleSmall,
            ),
            TextField(
              key: const Key('sale-change-from'),
              controller: _from,
              decoration: const InputDecoration(
                labelText: 'From, such as 2027-04-01',
              ),
            ),
            TextField(
              key: const Key('sale-change-price'),
              controller: _price,
              decoration: const InputDecoration(
                labelText: 'The new price, if it changes',
              ),
            ),
            const SizedBox(height: 12),
            const Text(
              'If some instalments are already due, how should the rest change?',
            ),
            for (final choice in const [
              ('catch_up', 'Catch up in the next instalment'),
              ('spread', 'Spread the difference over the rest'),
              ('new_plan', 'Pay the rest under a new plan'),
            ])
              ListTile(
                key: Key('sale-reshape-${choice.$1}'),
                dense: true,
                contentPadding: EdgeInsets.zero,
                leading: Icon(
                  _reshape == choice.$1
                      ? Icons.radio_button_checked
                      : Icons.radio_button_unchecked,
                ),
                title: Text(choice.$2),
                onTap: () => setState(() => _reshape = choice.$1),
              ),
            if (_reshape == 'new_plan') ...[
              TextField(
                key: const Key('sale-change-instalments'),
                controller: _instalments,
                decoration: const InputDecoration(
                  labelText: 'How many instalments for the rest',
                ),
              ),
              TextField(
                key: const Key('sale-change-first-due'),
                controller: _firstDue,
                decoration: const InputDecoration(
                  labelText: 'The first of them is due on, such as 2027-05-31',
                ),
              ),
            ],
            const SizedBox(height: 12),
            FilledButton(
              key: const Key('sale-change'),
              onPressed: _busy
                  ? null
                  : () => _do(
                      () => _service.state({
                        'number': widget.number,
                        'from': _from.text,
                        'price': _price.text,
                        'reshape': _reshape,
                        if (_reshape == 'new_plan') ...{
                          'instalments': _instalments.text,
                          'first_due': _firstDue.text,
                        },
                      }),
                    ),
              child: const Text('Record the change'),
            ),
            if (held.revisions.length > 1) ...[
              const Divider(height: 32),
              Text('Every revision', style: theme.textTheme.titleSmall),
              for (final one in held.revisions)
                Text(
                  'Revision ${one.revision}, from ${one.from}, recorded ${one.recordedOn}: '
                  '${_written(context, one.price, one.currency)} in ${one.instalments} instalments',
                ),
            ],
          ],
        ],
      ),
    );
  }
}

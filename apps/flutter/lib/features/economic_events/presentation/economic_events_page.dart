// What happened, before it is posted: the events as known on a day, how far each order has been delivered and accepted, the events
// a correction replaced, and a form to write one down.
//
// Nothing is posted from here. A missing amount is shown as missing, never as zero, and the page says why the event was refused in the
// engine's own words.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/locale/language.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/economic_events/data/economic_events.dart';

int _placesIn(String exact) {
  final point = exact.indexOf('.');
  return point < 0 ? 0 : exact.length - point - 1;
}

class EconomicEventsPage extends StatefulWidget {
  const EconomicEventsPage({super.key, this.service});

  final EconomicEventsService? service;

  @override
  State<EconomicEventsPage> createState() => _EconomicEventsPageState();
}

class _EconomicEventsPageState extends State<EconomicEventsPage> {
  late final EconomicEventsService _service =
      widget.service ?? EconomicEventsService.instance;
  final Map<String, TextEditingController> _fields = {
    for (final key in [
      'reference',
      'day',
      'counterparty',
      'amount',
      'currency',
      'resource',
      'quantity',
      'unit',
      'sale',
      'corrects',
      'description',
    ])
      key: TextEditingController(),
  };
  final TextEditingController _knownOn = TextEditingController();

  EventsKnown? _held;
  String? _kind;
  String? _trouble;
  String? _said;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _do(() async {});
  }

  @override
  void dispose() {
    for (final one in _fields.values) {
      one.dispose();
    }
    _knownOn.dispose();
    super.dispose();
  }

  Future<void> _do(Future<void> Function() act) async {
    setState(() {
      _busy = true;
      _trouble = null;
    });
    try {
      await act();
      final knownOn = _knownOn.text.trim();
      final held = await _service.read(
        knownOn: knownOn.isEmpty ? null : knownOn,
      );
      if (!mounted) return;
      setState(() {
        _held = held;
        _kind ??= held.kinds.isEmpty ? null : held.kinds.first.kind;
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

  Future<void> _record() async {
    final answer = await _service.record({
      'kind': _kind ?? '',
      for (final entry in _fields.entries) entry.key: entry.value.text,
    });
    _said = answer['admission'] == 'repeat'
        ? 'This event was already written down; nothing was added.'
        : answer['admission'] == 'conflict'
        ? (answer['note'] as String? ??
              'Another event has this reference. Both are kept.')
        : 'Written down. It is not posted.';
  }

  Widget _field(String key, String label) => TextField(
    key: Key('event-$key'),
    controller: _fields[key],
    decoration: InputDecoration(labelText: label),
  );

  String _line(BuildContext context, EconomicEvent one) {
    final parts = <String>[
      '${one.day}: ${one.kindName}',
      if (one.counterparty != null) one.counterparty!,
      if (one.amount != null && one.currency != null)
        context.amount(
          one.amount!,
          one.currency!,
          places: _placesIn(one.amount!),
        ),
      if (one.amountMissing) 'amount not given',
      ...one.goods,
    ];
    return parts.join(', ');
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = _held;
    EventKind? chosen;
    for (final one in held?.kinds ?? const <EventKind>[]) {
      if (one.kind == _kind) chosen = one;
    }
    return Scaffold(
      appBar: AppBar(
        title: Text(context.say('What happened, before it is posted')),
      ),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_trouble != null) ...[
            Text(
              _trouble!,
              key: const Key('event-trouble'),
              style: TextStyle(color: theme.colorScheme.error),
            ),
            const SizedBox(height: 12),
          ],
          if (_said != null) ...[
            Text(_said!, key: const Key('event-said')),
            const SizedBox(height: 12),
          ],
          if (_busy) const LinearProgressIndicator(),
          TextField(
            key: const Key('event-known-on'),
            controller: _knownOn,
            decoration: const InputDecoration(
              labelText: 'As known on, such as 2027-01-15 (today if empty)',
            ),
            onSubmitted: (_) => _do(() async {}),
          ),
          if (held != null) ...[
            const SizedBox(height: 12),
            Text(held.note, style: theme.textTheme.bodySmall),
            if (held.events.isEmpty)
              const Padding(
                padding: EdgeInsets.only(top: 12),
                child: Text('Nothing written down yet.'),
              ),
            for (final one in held.events)
              ListTile(
                key: Key('event-${one.reference}'),
                dense: true,
                contentPadding: EdgeInsets.zero,
                title: Text(_line(context, one)),
                subtitle: Text(
                  '${one.reference}, written down ${one.recordedOn}'
                  '${one.sale == null ? '' : ', under sale ${one.sale}'}'
                  '${one.corrects == null ? '' : ', corrects ${one.corrects}'}',
                ),
              ),
            for (final one in held.orders)
              Padding(
                padding: const EdgeInsets.only(top: 8),
                child: Text(
                  'Order ${one.order}: ${one.ordered} ${one.unit} ${one.resource} ordered, '
                  '${one.delivered ?? '?'} delivered, ${one.accepted ?? '?'} accepted, '
                  '${one.stillToDeliver ?? '?'} still to deliver.',
                  key: Key('order-${one.order}'),
                ),
              ),
            if (held.replaced.isNotEmpty) ...[
              const Divider(height: 32),
              Text(
                'Replaced by a correction',
                style: theme.textTheme.titleSmall,
              ),
              for (final one in held.replaced)
                Text(
                  '${one.reference}: ${_line(context, one)}',
                  key: Key('replaced-${one.reference}'),
                ),
            ],
            const Divider(height: 32),
            Text('Write down what happened', style: theme.textTheme.titleSmall),
            DropdownButton<String>(
              key: const Key('event-kind'),
              value: _kind,
              isExpanded: true,
              items: [
                for (final one in held.kinds)
                  DropdownMenuItem(value: one.kind, child: Text(one.name)),
              ],
              onChanged: (value) => setState(() => _kind = value),
            ),
            _field('reference', 'Your reference for it, such as D-1'),
            _field('day', 'The day it happened, such as 2027-01-08'),
            _field('counterparty', 'Who with'),
            if (chosen?.money != 'never') ...[
              _field('amount', 'How much money, if known'),
              _field('currency', 'In which currency, such as USD'),
            ],
            if (chosen?.goods != 'never') ...[
              _field('resource', 'What moved, such as widget'),
              _field('quantity', 'How much of it, such as 7'),
              _field('unit', 'In which unit, such as each or kg'),
            ],
            _field('sale', 'The sale paid over time it is under, if any'),
            _field('corrects', 'The reference of an event it corrects, if any'),
            _field('description', 'A note'),
            const SizedBox(height: 12),
            FilledButton(
              key: const Key('event-record'),
              onPressed: _busy ? null : () => _do(_record),
              child: const Text('Write it down'),
            ),
          ],
        ],
      ),
    );
  }
}

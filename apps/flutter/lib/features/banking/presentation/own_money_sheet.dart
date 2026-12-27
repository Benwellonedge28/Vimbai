import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';

/// Asks for a money that a group of people keeps among themselves. Nothing is guessed: the decimal places are asked for too.
class OwnMoneySheet extends StatefulWidget {
  const OwnMoneySheet({super.key});

  @override
  State<OwnMoneySheet> createState() => _OwnMoneySheetState();
}

class _OwnMoneySheetState extends State<OwnMoneySheet> {
  final _form = GlobalKey<FormState>();
  final _name = TextEditingController();
  final _code = TextEditingController();
  final _community = TextEditingController();
  final _minutes = TextEditingController(text: '60');
  OwnMoneyKind _kind = OwnMoneyKind.local;
  int? _places;

  @override
  void dispose() {
    for (final one in [_name, _code, _community, _minutes]) {
      one.dispose();
    }
    super.dispose();
  }

  String? _needed(String? text) =>
      (text ?? '').trim().isEmpty ? 'Fill this in' : null;

  void _done() {
    if (!(_form.currentState?.validate() ?? false)) return;
    Navigator.of(context).pop(
      OwnMoney(
        code: _code.text.trim().toUpperCase(),
        name: _name.text.trim(),
        community: _community.text.trim(),
        kind: _kind,
        decimalPlaces: _places!,
        minutes: _kind == OwnMoneyKind.timeBased
            ? int.parse(_minutes.text)
            : null,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      child: SingleChildScrollView(
        padding: EdgeInsets.fromLTRB(
          16,
          16,
          16,
          16 + MediaQuery.of(context).viewInsets.bottom,
        ),
        child: Form(
          key: _form,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                'A money of your own',
                style: Theme.of(context).textTheme.titleLarge,
              ),
              const SizedBox(height: 8),
              const Text(
                'For vouchers, hours or credit that a group keeps among itself. '
                'It has no value in other money until you give a rate.',
              ),
              TextFormField(
                controller: _name,
                decoration: const InputDecoration(labelText: 'Its name'),
                validator: _needed,
              ),
              TextFormField(
                controller: _code,
                decoration: const InputDecoration(
                  labelText: 'A short code',
                  hintText: 'HOURS',
                ),
                textCapitalization: TextCapitalization.characters,
                validator: (text) =>
                    RegExp(r'^[A-Za-z0-9]{2,12}$').hasMatch((text ?? '').trim())
                    ? null
                    : 'Two to twelve letters or digits',
              ),
              TextFormField(
                controller: _community,
                decoration: const InputDecoration(labelText: 'Who keeps it'),
                validator: _needed,
              ),
              DropdownButtonFormField<OwnMoneyKind>(
                initialValue: _kind,
                isExpanded: true,
                decoration: const InputDecoration(labelText: 'What it is'),
                items: [
                  for (final one in OwnMoneyKind.values)
                    DropdownMenuItem(value: one, child: Text(one.inWords)),
                ],
                onChanged: (one) => setState(() => _kind = one ?? _kind),
              ),
              if (_kind == OwnMoneyKind.timeBased)
                TextFormField(
                  controller: _minutes,
                  decoration: const InputDecoration(
                    labelText: 'Minutes of work in one unit',
                  ),
                  keyboardType: TextInputType.number,
                  inputFormatters: [
                    FilteringTextInputFormatter.digitsOnly,
                    LengthLimitingTextInputFormatter(6),
                  ],
                  validator: (text) => (int.tryParse(text ?? '') ?? 0) > 0
                      ? null
                      : 'More than nothing',
                ),
              DropdownButtonFormField<int>(
                initialValue: _places,
                isExpanded: true,
                decoration: const InputDecoration(
                  labelText: 'How it is divided',
                ),
                items: const [
                  DropdownMenuItem(value: 0, child: Text('Only whole units')),
                  DropdownMenuItem(value: 1, child: Text('Tenths, as in 1.5')),
                  DropdownMenuItem(
                    value: 2,
                    child: Text('Hundredths, as in 1.25'),
                  ),
                  DropdownMenuItem(
                    value: 3,
                    child: Text('Thousandths, as in 1.125'),
                  ),
                ],
                validator: (places) => places == null ? 'Choose one' : null,
                onChanged: (places) => setState(() => _places = places),
              ),
              const SizedBox(height: 16),
              FilledButton(onPressed: _done, child: const Text('Add it')),
            ],
          ),
        ),
      ),
    );
  }
}

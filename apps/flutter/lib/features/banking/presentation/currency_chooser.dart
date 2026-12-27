import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';

/// The world's currencies, searchable, so the owner picks from the list rather than typing a code.
class CurrencyChooser extends StatefulWidget {
  const CurrencyChooser({super.key, required this.offered});

  final List<IsoCurrency> offered;

  @override
  State<CurrencyChooser> createState() => _CurrencyChooserState();
}

class _CurrencyChooserState extends State<CurrencyChooser> {
  String _asked = '';

  @override
  Widget build(BuildContext context) {
    final wanted = _asked.trim().toLowerCase();
    final shown = [
      for (final one in widget.offered)
        if (wanted.isEmpty ||
            one.code.toLowerCase().contains(wanted) ||
            one.name.toLowerCase().contains(wanted))
          one,
    ];
    return SafeArea(
      child: Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.of(context).viewInsets.bottom,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 16, 16, 8),
              child: TextField(
                decoration: const InputDecoration(
                  labelText: 'Which currency',
                  hintText: 'USD, or dollar',
                ),
                onChanged: (value) => setState(() => _asked = value),
              ),
            ),
            Flexible(
              child: ListView.builder(
                shrinkWrap: true,
                itemCount: shown.length,
                itemBuilder: (context, index) {
                  final one = shown[index];
                  return ListTile(
                    title: Text('${one.code} · ${one.name}'),
                    subtitle: Text(
                      one.inUse
                          ? one.placesWord
                          : '${one.ended}. ${one.placesWord}',
                    ),
                    onTap: () => Navigator.of(context).pop(one),
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

// Counting the notes and coins in a cash box or a till.
//
// The person types how many there are of each; the total is worked out here, exactly. Which notes and coins there are is the
// engine's answer. It may not know a new one, so there is always a line for cash that is not in the list.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';

class CountCashSheet extends StatefulWidget {
  const CountCashSheet({
    super.key,
    required this.currency,
    required this.pieces,
  });

  final String currency;
  final List<CashPiece> pieces;

  static Future<ExactAmount?> show(
    BuildContext context, {
    required String currency,
    required List<CashPiece> pieces,
  }) => showModalBottomSheet<ExactAmount>(
    context: context,
    isScrollControlled: true,
    builder: (_) => CountCashSheet(currency: currency, pieces: pieces),
  );

  @override
  State<CountCashSheet> createState() => _CountCashSheetState();
}

class _CountCashSheetState extends State<CountCashSheet> {
  late final List<TextEditingController> _counts = [
    for (final _ in widget.pieces) TextEditingController(),
  ];
  final _other = TextEditingController();

  @override
  void dispose() {
    for (final one in _counts) {
      one.dispose();
    }
    _other.dispose();
    super.dispose();
  }

  /// Null while the line for other cash holds something that is no figure.
  ExactAmount? get _total {
    final said = _other.text.trim();
    var total = said.isEmpty ? ExactAmount.zero : ExactAmount.tryParse(said);
    if (total == null || total.isNegative) return null;
    for (final (index, piece) in widget.pieces.indexed) {
      final count = _counts[index].text;
      if (count.isEmpty) continue;
      total = total! + piece.face * ExactAmount.parse(count);
    }
    return total;
  }

  @override
  Widget build(BuildContext context) {
    final total = _total;
    return SafeArea(
      child: Padding(
        padding: EdgeInsets.fromLTRB(
          16,
          16,
          16,
          MediaQuery.of(context).viewInsets.bottom + 16,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Count the cash (${widget.currency})',
              style: Theme.of(context).textTheme.titleLarge,
            ),
            Flexible(
              child: SingleChildScrollView(
                child: Column(
                  children: [
                    for (final (index, piece) in widget.pieces.indexed)
                      TextField(
                        controller: _counts[index],
                        keyboardType: TextInputType.number,
                        inputFormatters: [
                          FilteringTextInputFormatter.digitsOnly,
                        ],
                        onChanged: (_) => setState(() {}),
                        decoration: InputDecoration(
                          labelText:
                              'How many ${piece.face.toDecimalString()} '
                              '${piece.isCoin ? 'coins' : 'notes'}',
                        ),
                      ),
                    TextField(
                      controller: _other,
                      keyboardType: const TextInputType.numberWithOptions(
                        decimal: true,
                      ),
                      onChanged: (_) => setState(() {}),
                      decoration: InputDecoration(
                        labelText: 'Other cash, as an amount',
                        helperText: 'Notes or coins that are not in the list',
                        errorText: total == null
                            ? 'That is not a figure.'
                            : null,
                      ),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 12),
            if (total != null)
              Text(
                'In all ${total.toDecimalString()}',
                style: const TextStyle(fontWeight: FontWeight.bold),
              ),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                TextButton(
                  onPressed: () => Navigator.of(context).pop(),
                  child: const Text('Not now'),
                ),
                const SizedBox(width: 8),
                ElevatedButton(
                  onPressed: total == null
                      ? null
                      : () => Navigator.of(context).pop(total),
                  child: const Text('Use this total'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

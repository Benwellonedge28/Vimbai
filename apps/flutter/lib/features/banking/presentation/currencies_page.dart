// The currencies this Book keeps, and the world's list it chooses from.
//
// A Book declares the money it deals in, and the engine answers how many decimal places each one's money has. This
// screen offers the whole catalogue rather than a typed code, because a code typed by hand is how a Book ends up
// rounding yen to cents.
import 'package:flutter/material.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/features/banking/data/currencies.dart';
import 'package:vimbai_mobile_client/features/banking/presentation/change_book_money_page.dart';
import 'package:vimbai_mobile_client/features/banking/presentation/currency_chooser.dart';
import 'package:vimbai_mobile_client/features/banking/presentation/own_money_sheet.dart';

class CurrenciesPage extends StatefulWidget {
  const CurrenciesPage({super.key, this.service, this.today});

  final CurrencyService? service;

  /// The day the engine seeds its defaults for. Fixed in a test so the page cannot drift with the clock.
  final String? today;

  @override
  State<CurrenciesPage> createState() => _CurrenciesPageState();
}

class _CurrenciesPageState extends State<CurrenciesPage> {
  late final CurrencyService _service =
      widget.service ?? CurrencyService.instance;

  CurrencyBook _book = CurrencyBook.none;
  List<IsoCurrency> _catalogue = const [];
  Object? _failure;
  bool _reading = true;
  bool _working = false;
  String? _said;

  @override
  void initState() {
    super.initState();
    _load();
  }

  String get _today {
    final fixed = widget.today;
    if (fixed != null && fixed.isNotEmpty) return fixed;
    final now = DateTime.now();
    final month = now.month.toString().padLeft(2, '0');
    final day = now.day.toString().padLeft(2, '0');
    return '${now.year}-$month-$day';
  }

  Future<void> _load() async {
    setState(() {
      _reading = true;
      _failure = null;
    });
    try {
      final book = await _service.read();
      final catalogue = await _service.catalogue();
      if (!mounted) return;
      setState(() {
        _book = book;
        _catalogue = catalogue;
        _reading = false;
      });
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _reading = false;
        _failure = failure;
      });
    }
  }

  /// Asks the engine to add a currency, then reads back what the Book now keeps.
  Future<void> _add(IsoCurrency chosen) => _send(
    code: chosen.code,
    name: chosen.name,
    send: () => _service.add(chosen.code, today: _today),
  );

  Future<void> _send({
    required String code,
    required String name,
    required Future<void> Function() send,
  }) async {
    setState(() {
      _working = true;
      _said = null;
    });
    try {
      await send();
      final book = await _service.read();
      if (!mounted) return;
      setState(() {
        _book = book;
        _working = false;
        // only what the Book says about itself confirms it
        _said = book.holds(code)
            ? '$name added. Money in this Book can now be kept in it.'
            : '$name was sent, but the Book does not show it yet. '
                  'Open this page again to see whether it was added.';
      });
    } catch (failure) {
      if (!mounted) return;
      setState(() {
        _working = false;
        _said = CouldNotRead.reasonOf(failure);
      });
    }
  }

  Future<void> _choose() async {
    // money that has been withdrawn comes last, because old documents may still need it
    final offered = [
      for (final used in [true, false])
        for (final one in _catalogue)
          if (one.inUse == used && !_book.holds(one.code)) one,
    ];
    final chosen = await showModalBottomSheet<IsoCurrency>(
      context: context,
      isScrollControlled: true,
      builder: (context) => CurrencyChooser(offered: offered),
    );
    if (chosen != null) await _add(chosen);
  }

  Future<void> _addOwn() async {
    final money = await showModalBottomSheet<OwnMoney>(
      context: context,
      isScrollControlled: true,
      builder: (context) => const OwnMoneySheet(),
    );
    if (money == null) return;
    await _send(
      code: money.code,
      name: money.name,
      send: () => _service.addOwn(money, today: _today),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('The currencies you keep')),
      body: _reading
          ? const Center(child: CircularProgressIndicator())
          : _failure != null
          ? CouldNotRead(
              what: 'the currencies',
              error: _failure,
              onRetry: _load,
            )
          : ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Text(
                  'This Book keeps its money in these. Every amount is held exactly, to the '
                  'decimal places each currency actually has.',
                  style: Theme.of(context).textTheme.bodyMedium,
                ),
                const SizedBox(height: 12),
                if (_book.empty)
                  const Text(
                    'No currency yet. Add the money this Book deals in.',
                  ),
                for (final one in _book.held)
                  ListTile(
                    leading: const Icon(Icons.payments_outlined),
                    title: Text(one.code),
                    subtitle: Text(one.reading),
                  ),
                if (_said != null) ...[
                  const SizedBox(height: 12),
                  Text(_said!, style: Theme.of(context).textTheme.bodyMedium),
                ],
                const SizedBox(height: 16),
                FilledButton.icon(
                  onPressed: _working || _catalogue.isEmpty ? null : _choose,
                  icon: const Icon(Icons.add),
                  label: const Text('Add a currency'),
                ),
                const SizedBox(height: 8),
                OutlinedButton(
                  onPressed: _working ? null : _addOwn,
                  child: const Text('Add a money of your own'),
                ),
                const SizedBox(height: 8),
                OutlinedButton(
                  onPressed: () => Navigator.of(context).push(
                    MaterialPageRoute<void>(
                      builder: (context) =>
                          ChangeBookMoneyPage(service: _service),
                    ),
                  ),
                  child: const Text('Money this Book keeps'),
                ),
                if (_working)
                  const Padding(
                    padding: EdgeInsets.only(top: 12),
                    child: LinearProgressIndicator(),
                  ),
              ],
            ),
    );
  }
}

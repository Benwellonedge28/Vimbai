// Personal finance: recurring bills/income, debts, investments and tax.
import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/personal_finance/data/personal_finance_service.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

/// What this page reads, so a test can drive its loading, failed and empty states without a server. The real thing is
/// the engine, through the service; nothing else about the page changes when it is swapped.
abstract class PersonalFinanceReads {
  Future<List<Map<String, dynamic>>> recurring();
  Future<List<Map<String, dynamic>>> debts();
  Future<Map<String, dynamic>> portfolio();
}

class _EnginePersonalFinance implements PersonalFinanceReads {
  final _pf = PersonalFinanceService.instance;

  @override
  Future<List<Map<String, dynamic>>> recurring() => _pf.listRecurring();

  @override
  Future<List<Map<String, dynamic>>> debts() => _pf.listDebts();

  @override
  Future<Map<String, dynamic>> portfolio() => _pf.portfolio();
}

final PersonalFinanceReads _enginePersonalFinance = _EnginePersonalFinance();

class PersonalFinancePage extends StatefulWidget {
  const PersonalFinancePage({super.key, this.reads});

  /// Left out in the app; a test passes its own so a failed read can be watched.
  final PersonalFinanceReads? reads;

  @override
  State<PersonalFinancePage> createState() => _PersonalFinancePageState();
}

class _PersonalFinancePageState extends State<PersonalFinancePage> {
  final _pf = PersonalFinanceService.instance;
  int _section = 0; // 0 recurring, 1 debts, 2 investments, 3 tax

  List<Map<String, dynamic>> _recurring = [];
  List<Map<String, dynamic>> _debts = [];
  Map<String, dynamic> _portfolio = {};
  Map<String, dynamic>? _taxResult;

  /// A read that failed is its own state, not an empty list: showing "no debts yet" after a failed read tells a person
  /// their work is gone when it is merely unread, and a snackbar slides away while they are still reading it.
  bool _loading = true;
  Object? _error;

  @override
  void initState() {
    super.initState();
    _reload();
  }

  PersonalFinanceReads get _reads => widget.reads ?? _enginePersonalFinance;

  Future<void> _reload() async {
    if (mounted) {
      setState(() {
        _loading = true;
        _error = null;
      });
    }
    try {
      if (_section == 0) {
        _recurring = await _reads.recurring();
      } else if (_section == 1) {
        _debts = await _reads.debts();
      } else if (_section == 2) {
        final j = await _reads.portfolio();
        _portfolio = j;
      }
    } catch (e) {
      _error = e;
    }
    if (mounted) {
      setState(() {
        _loading = false;
      });
    }
  }

  /// Loading, then what went wrong, then the list: in that order, because an empty list means something different once a
  /// read has answered.
  Widget _read(String what, Widget whenEmpty, Widget Function() whenRead) {
    if (_loading) return const Center(child: CircularProgressIndicator());
    if (_error != null) {
      return CouldNotRead(what: what, error: _error, onRetry: _reload);
    }
    return whenRead();
  }

  void _say(String message) {
    ScaffoldMessenger.of(
      context,
    ).showSnackBar(SnackBar(content: Text(message)));
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(context.say('Personal finance'))),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _section,
        onDestinationSelected: (i) {
          _section = i;
          _taxResult = null;
          _reload();
        },
        destinations: [
          NavigationDestination(
            icon: Icon(Icons.repeat),
            label: context.say('Recurring'),
          ),
          NavigationDestination(
            icon: Icon(Icons.account_balance),
            label: context.say('Debts'),
          ),
          NavigationDestination(
            icon: Icon(Icons.trending_up),
            label: context.say('Investments'),
          ),
          NavigationDestination(
            icon: Icon(Icons.calculate),
            label: context.say('Tax'),
          ),
        ],
      ),
      body: _section == 0
          ? _recurringView()
          : _section == 1
          ? _debtsView()
          : _section == 2
          ? _investmentsView()
          : _taxView(),
      floatingActionButton: _section == 0
          ? FloatingActionButton(
              heroTag: 'recurring-add',
              onPressed: _addRecurring,
              child: const Icon(Icons.add),
            )
          : _section == 1
          ? FloatingActionButton(
              heroTag: 'debt-add',
              onPressed: _addDebt,
              child: const Icon(Icons.add),
            )
          : _section == 2
          ? FloatingActionButton(
              heroTag: 'inv-add',
              onPressed: _addInvestment,
              child: const Icon(Icons.add),
            )
          : null,
    );
  }

  Widget _recurringView() {
    return _read(
      context.say('Your recurring transactions'),
      Center(child: Text(context.say('No recurring transactions yet.'))),
      _recurringList,
    );
  }

  Widget _recurringList() {
    if (_recurring.isEmpty) {
      return Center(child: Text(context.say('No recurring transactions yet.')));
    }
    return ListView.builder(
      itemCount: _recurring.length,
      itemBuilder: (ctx, i) {
        final r = _recurring[i];
        final due = r['due'] == true;
        return ListTile(
          leading: Icon(
            r['kind'] == 'income' ? Icons.south_west : Icons.north_east,
            color: due ? Colors.orange : null,
          ),
          title: Text(r['description']),
          subtitle: Text(
            context
                .sayWith('{currency} {amount} - {frequency} - next {nextdue}', {
                  'currency': (r['currency']).toString(),
                  'amount': (r['amount']).toString(),
                  'frequency': context.say((r['frequency']).toString()),
                  'nextdue': (r['next_due']).toString(),
                }),
          ),
          trailing: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              if (due)
                TextButton(
                  onPressed: () async {
                    await _pf.runRecurring(r['id'] as String);
                    _reload();
                  },
                  child: Text(context.say('Record')),
                ),
              IconButton(
                icon: const Icon(Icons.delete_outline),
                onPressed: () async {
                  await _pf.deleteRecurring(r['id'] as String);
                  _reload();
                },
              ),
            ],
          ),
        );
      },
    );
  }

  Future<void> _addRecurring() async {
    final desc = TextEditingController();
    final amount = TextEditingController();
    final due = TextEditingController(
      text: DateTime.now().toIso8601String().substring(0, 10),
    );
    String kind = 'bill';
    String freq = 'monthly';
    await showDialog(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDialog) => AlertDialog(
          title: Text(context.say('New recurring transaction')),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              SegmentedButton<String>(
                segments: [
                  ButtonSegment(
                    value: 'bill',
                    label: Text(context.say('Bill')),
                  ),
                  ButtonSegment(
                    value: 'income',
                    label: Text(context.say('Income')),
                  ),
                ],
                selected: {kind},
                onSelectionChanged: (s) => setDialog(() => kind = s.first),
              ),
              TextField(
                controller: desc,
                decoration: InputDecoration(
                  labelText: context.say('Description'),
                ),
              ),
              TextField(
                controller: amount,
                decoration: InputDecoration(labelText: context.say('Amount')),
                keyboardType: TextInputType.number,
              ),
              DropdownButtonFormField<String>(
                initialValue: freq,
                items: ['weekly', 'monthly', 'quarterly', 'yearly']
                    .map(
                      (f) => DropdownMenuItem(
                        value: f,
                        child: Text(context.say(f)),
                      ),
                    )
                    .toList(),
                onChanged: (v) => setDialog(() => freq = v ?? freq),
                decoration: InputDecoration(
                  labelText: context.say('Frequency'),
                ),
              ),
              TextField(
                controller: due,
                decoration: InputDecoration(
                  labelText: context.say('Next due (YYYY-MM-DD)'),
                ),
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () {
                Navigator.pop(ctx);
                final typed = ExactAmount.tryParse(amount.text);
                if (typed == null) {
                  _say(context.say('Amount must be a number, such as 250'));
                  return;
                }
                _pf
                    .createRecurring(
                      kind: kind,
                      description: desc.text,
                      amount: typed,
                      frequency: freq,
                      nextDue: due.text,
                    )
                    .then((_) => _reload());
              },
              child: Text(context.say('Save')),
            ),
          ],
        ),
      ),
    );
  }

  Widget _debtsView() {
    return _read(
      context.say('Your debts'),
      Center(child: Text(context.say('No debts tracked yet.'))),
      _debtsList,
    );
  }

  Widget _debtsList() {
    if (_debts.isEmpty) {
      return Center(child: Text(context.say('No debts tracked yet.')));
    }
    return ListView.builder(
      itemCount: _debts.length,
      itemBuilder: (ctx, i) {
        final d = _debts[i];
        final s = d['state'] as Map<String, dynamic>;
        return ListTile(
          leading: const Icon(Icons.account_balance),
          title: Text(d['name']),
          subtitle: Text(
            context.sayWith('Balance {balance} - pay {monthly}/mo - {left}', {
              'balance': (s['balance']).toString(),
              'monthly': (s['scheduled_monthly_payment']).toString(),
              'left':
                  (s['months_remaining'] == null
                          ? context.say('this payment never pays it off')
                          : context.sayWith('{months} months left', {
                              'months': '${s['months_remaining']}',
                            }))
                      .toString(),
            }),
          ),
          trailing: TextButton(
            onPressed: () => _payDebt(d['id'] as String, d['name'] as String),
            child: Text(context.say('Pay')),
          ),
        );
      },
    );
  }

  Future<void> _payDebt(String id, String name) async {
    final amount = TextEditingController();
    await showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.sayWith('Payment - {name}', {'name': '${name}'})),
        content: TextField(
          controller: amount,
          decoration: InputDecoration(labelText: context.say('Amount')),
          keyboardType: TextInputType.number,
        ),
        actions: [
          TextButton(
            onPressed: () {
              Navigator.pop(ctx);
              final typed = ExactAmount.tryParse(amount.text);
              if (typed == null) {
                _say(context.say('Amount must be a number, such as 250'));
                return;
              }
              _pf.payDebt(id, typed).then((_) => _reload());
            },
            child: Text(context.say('Record')),
          ),
        ],
      ),
    );
  }

  Future<void> _addDebt() async {
    final name = TextEditingController();
    final principal = TextEditingController();
    final rate = TextEditingController(text: '12');
    final term = TextEditingController(text: '24');
    await showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('New debt')),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: name,
              decoration: InputDecoration(labelText: context.say('Name')),
            ),
            TextField(
              controller: principal,
              decoration: InputDecoration(labelText: context.say('Principal')),
              keyboardType: TextInputType.number,
            ),
            TextField(
              controller: rate,
              decoration: InputDecoration(
                labelText: context.say('Annual rate %'),
              ),
              keyboardType: TextInputType.number,
            ),
            TextField(
              controller: term,
              decoration: InputDecoration(
                labelText: context.say('Term (months)'),
              ),
              keyboardType: TextInputType.number,
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () {
              final typed = ExactAmount.tryParse(principal.text);
              if (typed == null) {
                _say(context.say('Principal must be a number, such as 5000'));
                return;
              }
              final yearly = ExactAmount.tryParse(rate.text);
              if (yearly == null) {
                _say(context.say('Annual rate must be a number, such as 12.5'));
                return;
              }
              Navigator.pop(ctx);
              _pf
                  .createDebt(
                    name: name.text,
                    principal: typed,
                    annualRate: yearly,
                    termMonths: int.tryParse(term.text) ?? 1,
                    startedAt: DateTime.now().toIso8601String().substring(
                      0,
                      10,
                    ),
                  )
                  .then((_) => _reload());
            },
            child: Text(context.say('Save')),
          ),
        ],
      ),
    );
  }

  Widget _investmentsView() {
    return _read(
      context.say('Your investments'),
      Center(child: Text(context.say('No investments yet.'))),
      _investmentsList,
    );
  }

  Widget _investmentsList() {
    final invs = (_portfolio['investments'] as List? ?? [])
        .cast<Map<String, dynamic>>();
    final p = _portfolio['portfolio'] as Map<String, dynamic>? ?? {};
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.all(12),
          child: Text(
            context.sayWith('Portfolio: {value} (gain {gain})', {
              'value': (p['market_value'] ?? 0).toString(),
              'gain': (p['unrealized_gain'] ?? 0).toString(),
            }),
            style: const TextStyle(fontWeight: FontWeight.bold),
          ),
        ),
        Expanded(
          child: invs.isEmpty
              ? Center(child: Text(context.say('No investments yet.')))
              : ListView.builder(
                  itemCount: invs.length,
                  itemBuilder: (ctx, i) {
                    final iv = invs[i];
                    final gain = ExactAmount.fromJson(iv['unrealized_gain']);
                    return ListTile(
                      leading: const Icon(Icons.trending_up),
                      title: Text(iv['name']),
                      subtitle: Text(
                        context
                            .sayWith('{units} units @ {cost} - now {price}', {
                              'units': (iv['units']).toString(),
                              'cost': (iv['avg_cost']).toString(),
                              'price': (iv['last_price']).toString(),
                            }),
                      ),
                      trailing: Text(
                        '$gain',
                        style: TextStyle(
                          color: gain >= ExactAmount.zero
                              ? Colors.green
                              : Colors.red,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                    );
                  },
                ),
        ),
      ],
    );
  }

  Future<void> _addInvestment() async {
    final name = TextEditingController();
    final units = TextEditingController();
    final price = TextEditingController();
    await showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('New investment')),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: name,
              decoration: InputDecoration(labelText: context.say('Name')),
            ),
            TextField(
              controller: units,
              decoration: InputDecoration(labelText: context.say('Units')),
              keyboardType: TextInputType.number,
            ),
            TextField(
              controller: price,
              decoration: InputDecoration(
                labelText: context.say('Price per unit'),
              ),
              keyboardType: TextInputType.number,
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () {
              final typed = ExactAmount.tryParse(price.text);
              if (typed == null) {
                _say(context.say('Price must be a number, such as 12.50'));
                return;
              }
              final held = ExactAmount.tryParse(units.text);
              if (held == null) {
                _say(context.say('Units must be a number, such as 10'));
                return;
              }
              Navigator.pop(ctx);
              _pf
                  .createInvestment(
                    name: name.text,
                    initialUnits: held,
                    initialPrice: typed,
                  )
                  .then((_) => _reload());
            },
            child: Text(context.say('Save')),
          ),
        ],
      ),
    );
  }

  Widget _taxView() {
    final income = TextEditingController();
    final deductions = TextEditingController();
    final paye = TextEditingController();
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(
          context.say('Estimate your annual tax'),
          style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
        ),
        const SizedBox(height: 12),
        TextField(
          controller: income,
          decoration: InputDecoration(labelText: context.say('Annual income')),
          keyboardType: TextInputType.number,
        ),
        TextField(
          controller: deductions,
          decoration: InputDecoration(labelText: context.say('Deductions')),
          keyboardType: TextInputType.number,
        ),
        TextField(
          controller: paye,
          decoration: InputDecoration(
            labelText: context.say('PAYE already paid'),
          ),
          keyboardType: TextInputType.number,
        ),
        const SizedBox(height: 12),
        ElevatedButton(
          onPressed: () async {
            // A blank field means nothing claimed; anything else that is not a number is refused, not counted as nothing.
            ExactAmount? read(TextEditingController field) =>
                field.text.trim().isEmpty
                ? ExactAmount.zero
                : ExactAmount.tryParse(field.text);
            final earned = read(income);
            final claimed = read(deductions);
            final paid = read(paye);
            if (earned == null || claimed == null || paid == null) {
              _say(
                context.say('Income, deductions and PAYE paid must be numbers'),
              );
              return;
            }
            final j = await _pf.estimateTax(
              annualIncome: earned,
              deductions: claimed,
              payePaid: paid,
            );
            setState(() => _taxResult = j);
          },
          child: Text(context.say('Estimate')),
        ),
        if (_taxResult != null) ...[
          const SizedBox(height: 16),
          Text(
            context.sayWith('Taxable income: {value}', {
              'value': (_taxResult!['taxable_income']).toString(),
            }),
          ),
          Text(
            context.sayWith('Estimated tax: {value}', {
              'value': (_taxResult!['estimated_tax']).toString(),
            }),
          ),
          Text(
            context.sayWith('Effective rate: {value}', {
              'value': (_taxResult!['effective_rate']).toString(),
            }),
          ),
          Text(
            context.sayWith('Monthly withholding: {value}', {
              'value': (_taxResult!['monthly_withholding']).toString(),
            }),
          ),
          Text(
            context.sayWith('Balance due: {value}', {
              'value': (_taxResult!['balance_due']).toString(),
            }),
          ),
        ],
      ],
    );
  }
}

// NPO page - non-profit organizations, small to extra-large.
//
// Shows the user's non-profit organizations, the size band each is in
// (small / medium / large / extra_large) and the unlocked features,
// and gives a quick path to record a donation. All donor-grade
// reports (statement of activities, financial position) are one tap
// away - the kind of transparency donors and regulators expect.

import 'package:flutter/material.dart';

import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';

import 'package:vimbai_mobile_client/features/npo/data/npo_scale_service.dart';
import 'package:vimbai_mobile_client/core/locale/language.dart';

class NpoPage extends StatefulWidget {
  const NpoPage({super.key, this.service});

  /// The client the page talks to. A test hands it one that records the request instead of sending it.
  final NpoScaleService? service;

  @override
  State<NpoPage> createState() => _NpoPageState();
}

class _NpoPageState extends State<NpoPage> {
  late final NpoScaleService _npo = widget.service ?? NpoScaleService.instance;
  List<NpoOrg> _orgs = [];
  bool _loading = true;
  String? _error;
  String? _selectedOrgId;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final orgs = await _npo.myOrgs();
      if (!mounted) return;
      setState(() {
        _orgs = orgs;
        if (_selectedOrgId == null && orgs.isNotEmpty) {
          _selectedOrgId = orgs.first.id;
        }
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _loading = false;
        _error = context.say('Could not load organizations - are you offline?');
      });
    }
  }

  Future<void> _createOrg() async {
    final nameCtrl = TextEditingController();
    final revenueCtrl = TextEditingController();
    String orgType = 'nonprofit';
    final created = await showDialog<Map<String, String>>(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (ctx, setDialog) => AlertDialog(
            title: Text(context.say('New organization')),
            // Five organisation types plus two fields do not fit a short phone screen, so the choices scroll instead
            // of pushing the Create button out of reach.
            content: SingleChildScrollView(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  TextField(
                    controller: nameCtrl,
                    decoration: InputDecoration(
                      labelText: context.say('Organization name'),
                    ),
                  ),
                  RadioListTile<String>(
                    value: 'nonprofit',
                    groupValue: orgType,
                    onChanged: (v) => setDialog(() => orgType = v ?? orgType),
                    title: Text(context.say('Non-profit')),
                  ),
                  RadioListTile<String>(
                    value: 'commercial',
                    groupValue: orgType,
                    onChanged: (v) => setDialog(() => orgType = v ?? orgType),
                    title: Text(context.say('Business')),
                  ),
                  RadioListTile<String>(
                    value: 'partnership',
                    groupValue: orgType,
                    onChanged: (v) => setDialog(() => orgType = v ?? orgType),
                    title: Text(context.say('Partnership')),
                  ),
                  RadioListTile<String>(
                    value: 'company',
                    groupValue: orgType,
                    onChanged: (v) => setDialog(() => orgType = v ?? orgType),
                    title: Text(context.say('Private company')),
                  ),
                  RadioListTile<String>(
                    value: 'plc',
                    groupValue: orgType,
                    onChanged: (v) => setDialog(() => orgType = v ?? orgType),
                    title: Text(context.say('Public company (PLC)')),
                  ),
                  TextField(
                    controller: revenueCtrl,
                    keyboardType: TextInputType.number,
                    decoration: InputDecoration(
                      labelText: context.say('Annual revenue (USD, optional)'),
                    ),
                  ),
                ],
              ),
            ),
            actions: [
              TextButton(
                onPressed: () => Navigator.pop(ctx),
                child: Text(context.say('Cancel')),
              ),
              ElevatedButton(
                onPressed: () => Navigator.pop(ctx, {
                  'name': nameCtrl.text.trim(),
                  'revenue': revenueCtrl.text.trim(),
                  'org_type': orgType,
                }),
                child: Text(context.say('Create')),
              ),
            ],
          ),
        );
      },
    );
    if (created == null || (created['name'] ?? '').isEmpty) return;
    final typed = created['revenue']?.toString().trim() ?? '';
    final revenue = ExactAmount.tryParse(typed);
    if (typed.isNotEmpty && revenue == null) {
      // Revenue sets the size band, so a figure that is not a number is refused here rather than saved as nothing
      // and quietly shrinking the organisation.
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.say('Annual revenue must be a number, such as 50000'),
            ),
          ),
        );
      }
      return;
    }
    try {
      await _npo.createOrg(
        created['name']!,
        orgType: created['org_type'] ?? 'nonprofit',
        annualRevenue: revenue ?? ExactAmount.zero,
      );
      await _load();
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('That was not created: {reason}', {
                'reason': (CouldNotRead.reasonOf(e)).toString(),
              }),
            ),
          ),
        );
      }
    }
  }

  Future<void> _addRevenue(NpoOrg org) async {
    final amountCtrl = TextEditingController();
    final customerCtrl = TextEditingController();
    final result = await showDialog<Map<String, String>>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('Record sale')),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: customerCtrl,
              decoration: InputDecoration(labelText: context.say('Customer')),
            ),
            TextField(
              controller: amountCtrl,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: context.say('Amount (USD)'),
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text(context.say('Cancel')),
          ),
          ElevatedButton(
            onPressed: () => Navigator.pop(ctx, {
              'customer': customerCtrl.text.trim(),
              'amount': amountCtrl.text.trim(),
            }),
            child: Text(context.say('Save')),
          ),
        ],
      ),
    );
    if (result == null) return;
    final amount = ExactAmount.tryParse(result['amount']?.toString() ?? '');
    if (amount == null || amount.isNegative || amount.isZero) return;
    try {
      final resp = await _npo.addRevenue(
        org.id,
        amount,
        customer: result['customer'] ?? '',
      );
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('Receipt {receiptno} issued', {
                'receiptno': (resp['receipt_no']).toString(),
              }),
            ),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('That sale was not recorded: {reason}', {
                'reason': (CouldNotRead.reasonOf(e)).toString(),
              }),
            ),
          ),
        );
      }
    }
  }

  Future<void> _addPurchase(NpoOrg org) async {
    final vendorCtrl = TextEditingController();
    final descCtrl = TextEditingController();
    final amountCtrl = TextEditingController();
    final result = await showDialog<Map<String, String>>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('Record purchase (on credit)')),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: vendorCtrl,
              decoration: InputDecoration(
                labelText: context.say('Vendor name'),
              ),
            ),
            TextField(
              controller: descCtrl,
              decoration: InputDecoration(
                labelText: context.say('What was bought'),
              ),
            ),
            TextField(
              controller: amountCtrl,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: context.say('Amount (USD)'),
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text(context.say('Cancel')),
          ),
          ElevatedButton(
            onPressed: () => Navigator.pop(ctx, {
              'vendor': vendorCtrl.text.trim(),
              'desc': descCtrl.text.trim(),
              'amount': amountCtrl.text.trim(),
            }),
            child: Text(context.say('Save')),
          ),
        ],
      ),
    );
    if (result == null) return;
    final amount = ExactAmount.tryParse(result['amount']?.toString() ?? '');
    if ((result['vendor'] ?? '').isEmpty ||
        amount == null ||
        amount.isNegative ||
        amount.isZero) {
      return;
    }
    try {
      final vendorId = await _npo.addVendor(org.id, result['vendor']!);
      await _npo.recordPurchase(org.id, vendorId, result['desc'] ?? '', amount);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.say('Purchase recorded - it is now owed to the vendor'),
            ),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('That purchase was not recorded: {reason}', {
                'reason': (CouldNotRead.reasonOf(e)).toString(),
              }),
            ),
          ),
        );
      }
    }
  }

  Future<void> _showCreditors(NpoOrg org) async {
    try {
      final r = await _npo.creditorsReport(org.id);
      final creditors = (r['creditors'] as List<dynamic>).cast<Map>();
      if (!mounted) return;
      await showDialog(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(
            context.sayWith('{name} - creditors', {'name': '${org.name}'}),
          ),
          content: creditors.isEmpty
              ? Text(context.say('Nothing owed to vendors.'))
              : Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    for (final c in creditors)
                      Text(
                        context.sayWith('{vendor}: owed {owed} USD', {
                          'vendor': (c['vendor']).toString(),
                          'owed': (c['owed']).toString(),
                        }),
                      ),
                    const SizedBox(height: 8),
                    Text(
                      context.sayWith('Total owed: {totalowed} USD', {
                        'totalowed': (r['total_owed']).toString(),
                      }),
                      style: const TextStyle(fontWeight: FontWeight.bold),
                    ),
                  ],
                ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: Text(context.say('Close')),
            ),
          ],
        ),
      );
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith(
                'The creditors could not be read just now: {reason}',
                {'reason': (CouldNotRead.reasonOf(e)).toString()},
              ),
            ),
          ),
        );
      }
    }
  }

  Future<void> _showShareholders(NpoOrg org) async {
    try {
      final holders = await _npo.getShareholders(org.id);
      if (!mounted) return;
      await showDialog(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(
            context.sayWith('{name} - shareholders', {'name': '${org.name}'}),
          ),
          content: holders.isEmpty
              ? Text(context.say('No shareholders yet.'))
              : SizedBox(
                  width: 320,
                  child: SingleChildScrollView(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        for (final h in holders)
                          Padding(
                            padding: const EdgeInsets.only(bottom: 10),
                            child: Text(
                              context.sayWith(
                                '{name}: {shares} shares ({amountpaid} paid in). Investor verify code: {verifycode}',
                                {
                                  'name': (h['name']).toString(),
                                  'shares': (h['shares']).toString(),
                                  'amountpaid': (h['amount_paid']).toString(),
                                  'verifycode':
                                      (h['verify_code'] ??
                                              context.say('not issued'))
                                          .toString(),
                                },
                              ),
                            ),
                          ),
                      ],
                    ),
                  ),
                ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: Text(context.say('Close')),
            ),
          ],
        ),
      );
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith(
                'The shareholders could not be read just now: {reason}',
                {'reason': (CouldNotRead.reasonOf(e)).toString()},
              ),
            ),
          ),
        );
      }
    }
  }

  Future<void> _addDonation(NpoOrg org) async {
    final nameCtrl = TextEditingController();
    final amountCtrl = TextEditingController();
    final result = await showDialog<Map<String, String>>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(context.say('Record donation')),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: nameCtrl,
              decoration: InputDecoration(labelText: context.say('Donor name')),
            ),
            TextField(
              controller: amountCtrl,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: context.say('Amount (USD)'),
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text(context.say('Cancel')),
          ),
          ElevatedButton(
            onPressed: () => Navigator.pop(ctx, {
              'donor': nameCtrl.text.trim(),
              'amount': amountCtrl.text.trim(),
            }),
            child: Text(context.say('Save')),
          ),
        ],
      ),
    );
    if (result == null) return;
    final amount = ExactAmount.tryParse(result['amount']?.toString() ?? '');
    if ((result['donor'] ?? '').isEmpty ||
        amount == null ||
        amount.isNegative ||
        amount.isZero) {
      return;
    }
    try {
      final donorId = await _npo.addDonor(
        org.id,
        result['donor']!,
        'individual',
      );
      final resp = await _npo.addDonation(org.id, donorId, amount);
      if (mounted) {
        final receipt = resp['receipt'] as Map<String, dynamic>;
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('Receipt {receiptno} issued', {
                'receiptno': (receipt['receipt_no']).toString(),
              }),
            ),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith('That donation was not recorded: {reason}', {
                'reason': (CouldNotRead.reasonOf(e)).toString(),
              }),
            ),
          ),
        );
      }
    }
  }

  Future<void> _showReports(NpoOrg org) async {
    try {
      final pos = await _npo.positionReport(org.id);
      final act = await _npo.activitiesReport(org.id);
      if (!mounted) return;
      await showDialog(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(
            context.sayWith('{name} - reports', {'name': '${org.name}'}),
          ),
          content: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  context.say('Financial position'),
                  style: TextStyle(fontWeight: FontWeight.bold),
                ),
                Text(
                  context.sayWith('Assets: {assets}', {
                    'assets': (pos['assets']).toString(),
                  }),
                ),
                Text(
                  context.sayWith('Liabilities: {liabilities}', {
                    'liabilities': (pos['liabilities']).toString(),
                  }),
                ),
                Text(
                  context.sayWith('Net assets: {netassets}', {
                    'netassets': (pos['net_assets']).toString(),
                  }),
                ),
                const SizedBox(height: 12),
                Text(
                  context.say('Statement of activities'),
                  style: TextStyle(fontWeight: FontWeight.bold),
                ),
                for (final f in (act['funds'] as List<dynamic>))
                  Text(
                    context.sayWith('{fund}: net {net}', {
                      'fund': ((f as Map)['fund']).toString(),
                      'net': ((f)['net']).toString(),
                    }),
                  ),
                const SizedBox(height: 12),
                Text(
                  context.sayWith('Total net: {totalnet}', {
                    'totalnet': (act['total_net']).toString(),
                  }),
                ),
              ],
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: Text(context.say('Close')),
            ),
          ],
        ),
      );
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              context.sayWith(
                'The reports could not be read just now: {reason}',
                {'reason': (CouldNotRead.reasonOf(e)).toString()},
              ),
            ),
          ),
        );
      }
    }
  }

  static const Map<String, String> _typeLabels = {
    'nonprofit': 'non-profit',
    'commercial': 'business',
    'partnership': 'partnership',
    'company': 'private company',
    'plc': 'public company (PLC)',
  };

  static const Map<String, String> _bandLabels = {
    'sole_trader': 'Sole trader',
    'small': 'Small (community trust / business)',
    'medium': 'Medium (single office)',
    'large': 'Large (multi-branch)',
    'extra_large': 'Extra-large (federation / group)',
  };

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(context.say('Non-profit organizations')),
        actions: [
          // A bare plus tells a first-time user nothing; this is where an organisation starts.
          TextButton.icon(
            onPressed: _createOrg,
            icon: const Icon(Icons.add, size: 18),
            label: Text(context.say('New organization')),
          ),
        ],
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : RefreshIndicator(
              onRefresh: _load,
              child: Column(
                children: [
                  if (_error != null)
                    Padding(
                      padding: const EdgeInsets.all(12),
                      child: Text(
                        _error!,
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                    ),
                  Expanded(
                    child: _orgs.isEmpty
                        ? ListView(
                            children: [
                              Padding(
                                padding: EdgeInsets.all(24),
                                child: Text(
                                  context.say(
                                    'No organizations yet. Create one for your spaza shop, company, trust, church or NGO - Vimbai scales from a sole trader to a national federation.',
                                  ),
                                ),
                              ),
                            ],
                          )
                        : ListView.builder(
                            itemCount: _orgs.length,
                            itemBuilder: (ctx, i) {
                              final org = _orgs[i];
                              return Card(
                                child: ListTile(
                                  leading: const Icon(Icons.volunteer_activism),
                                  title: Text(org.name),
                                  subtitle: Text(
                                    context.sayWith(
                                      '{size} ({kind}), revenue {revenue} USD',
                                      {
                                        'size': context
                                            .say(
                                              _bandLabels[org.sizeBand] ??
                                                  org.sizeBand,
                                            )
                                            .toString(),
                                        'kind': context
                                            .say(
                                              _typeLabels[org.orgType] ??
                                                  org.orgType,
                                            )
                                            .toString(),
                                        'revenue':
                                            (org.annualRevenue
                                                    .toDecimalString())
                                                .toString(),
                                      },
                                    ),
                                  ),
                                  trailing: PopupMenuButton<String>(
                                    onSelected: (v) {
                                      if (v == 'donation') _addDonation(org);
                                      if (v == 'sale') _addRevenue(org);
                                      if (v == 'purchase') _addPurchase(org);
                                      if (v == 'reports') _showReports(org);
                                      if (v == 'creditors') _showCreditors(org);
                                      if (v == 'shareholders') {
                                        _showShareholders(org);
                                      }
                                    },
                                    itemBuilder: (ctx) => [
                                      if (org.orgType == 'commercial')
                                        PopupMenuItem(
                                          value: 'sale',
                                          child: Text(
                                            context.say('Record sale'),
                                          ),
                                        )
                                      else if (org.orgType == 'partnership' ||
                                          org.orgType == 'company' ||
                                          org.orgType == 'plc')
                                        PopupMenuItem(
                                          value: 'sale',
                                          child: Text(
                                            context.say('Record revenue'),
                                          ),
                                        )
                                      else
                                        PopupMenuItem(
                                          value: 'donation',
                                          child: Text(
                                            context.say('Record donation'),
                                          ),
                                        ),
                                      PopupMenuItem(
                                        value: 'purchase',
                                        child: Text(
                                          context.say('Record purchase'),
                                        ),
                                      ),
                                      PopupMenuItem(
                                        value: 'reports',
                                        child: Text(
                                          context.say('View reports'),
                                        ),
                                      ),
                                      PopupMenuItem(
                                        value: 'creditors',
                                        child: Text(
                                          context.say('Creditors (owed)'),
                                        ),
                                      ),
                                      if (org.orgType == 'company' ||
                                          org.orgType == 'plc')
                                        PopupMenuItem(
                                          value: 'shareholders',
                                          child: Text(
                                            context.say('Shareholders'),
                                          ),
                                        ),
                                    ],
                                  ),
                                ),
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

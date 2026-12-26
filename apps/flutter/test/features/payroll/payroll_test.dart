// Payroll, held to the engine.
//
// The ways this screen could mislead somebody are what is checked: taking off money nobody entered, posting figures other
// than the ones shown, opening a second run for a month that has one, and losing something a run already held.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/features/payroll/data/payroll_service.dart';
import 'package:vimbai_mobile_client/features/payroll/presentation/payroll_page.dart';

/// An engine that keeps runs as the real one does and answers with canned totals.
class _Engine {
  /// Every request, as `METHOD path?query`.
  final List<String> asked = [];
  final List<Map<String, dynamic>> sent = [];
  final Map<String, Map<String, dynamic>> runs = {};

  /// A refusal to give once, by the end of the address it is given at.
  final Map<String, String> refuse = {};

  /// The totals of the next run worked out: one person on 1000.00, 200.00 off, 45.00 paid by the business.
  String net = '800.000000';

  /// Whether the next run opened is kept and its answer lost on the way back.
  bool loseTheAnswer = false;

  int _revision = 0;

  Map<String, dynamic> hold(
    String reference, {
    String period = '2026-11',
    String status = 'draft',
    String runType = 'regular',
    Object? forEveryone,
    Object? people,
  }) => runs['run ${runs.length + 1}'] = {
    'id': 'run ${runs.length + 1}',
    'period': period,
    'reference': reference,
    'run_type': runType,
    'status': status,
    'revision': 'r${++_revision}',
    'currency': 'USD',
    'people_count': 1,
    'stated': {'for_everyone': forEveryone ?? [], 'people': people ?? []},
    'people': [
      {
        'name': 'Rudo',
        'lines': [
          {'name': 'Pay', 'effect': 'earning', 'amount': '1000.000000'},
          {
            'name': 'Income tax',
            'effect': 'deduction',
            'held_for': 'income_tax',
            'amount': '200.000000',
          },
          {'name': 'Levy', 'effect': 'employer', 'amount': '45.000000'},
        ],
        'gross': '1000.000000',
        'withheld': '200.000000',
        'net': net,
        'employer': '45.000000',
      },
    ],
    'totals': {
      'gross': '1000.000000',
      'withheld': '200.000000',
      'held_for': {'income_tax': '200.000000', 'pension': '0.000000'},
      'net': net,
      'employer': '45.000000',
      'cost': '1045.000000',
    },
  };

  late final PayrollService service = PayrollService.fresh()
    ..useClient(MockClient((request) async => _answer(request)));

  http.Response _answer(http.Request request) {
    final path = request.url.path.split('/accounting/').last;
    asked.add('${request.method} $path');
    final body = request.body.isEmpty
        ? <String, dynamic>{}
        : jsonDecode(request.body) as Map<String, dynamic>;
    sent.add(body);
    for (final end in refuse.keys.toList()) {
      if (path.endsWith(end)) {
        return http.Response(jsonEncode({'error': refuse.remove(end)}), 422);
      }
    }
    if (path == 'payroll') return http.Response(jsonEncode([_booked]), 200);
    final parts = path.split('/').map(Uri.decodeComponent).toList();
    if (parts.length == 1) {
      if (request.method == 'POST') {
        final reference = body['reference'] as String;
        final held = runs.values.where((run) => run['reference'] == reference);
        final run = held.isNotEmpty
            ? held.single
            : hold(
                reference,
                period: body['period'] as String,
                runType: body['run_type'] as String,
                forEveryone: body['for_everyone'],
                people: body['people'],
              );
        if (loseTheAnswer) {
          loseTheAnswer = false;
          throw http.ClientException('The connection closed.');
        }
        return _ok(run);
      }
      final period = request.url.queryParameters['period'];
      return http.Response(
        jsonEncode([
          for (final run in runs.values)
            if (run['period'] == period)
              {...run}
                ..remove('people')
                ..remove('stated'),
        ]),
        200,
      );
    }
    final run = runs[parts[1]]!;
    if (body.containsKey('revision') && body['revision'] != run['revision']) {
      return http.Response('{"error":"This pay run has changed."}', 409);
    }
    if (request.method == 'PUT') run['status'] = 'draft';
    if (parts.length > 2) {
      run['status'] = {
        'approve': 'approved',
        'cancel': 'cancelled',
        'post': 'posted',
      }[parts[2]];
    }
    if (request.method != 'GET') run['revision'] = 'r${++_revision}';
    return _ok(run);
  }

  static http.Response _ok(Object body) => http.Response(jsonEncode(body), 200);

  static const Map<String, dynamic> _booked = {
    'period': '2026-11',
    'reference_number': 'PAY 2026-11',
    'gross_wages': '1000.000000',
    'withheld': '200.000000',
    'employer_contributions': '45.000000',
    'net_pay': '800.000000',
    'total_cost': '1045.000000',
    'wages_account': '6250',
    'deductions_account': '2260',
    'net_account': '2250',
    'journal_entry_id': 'entry-1',
    'entry_date': '2026-11-30',
  };

  Map<String, dynamic> bodyOf(String request) =>
      sent[asked.lastIndexOf(request)];
}

Future<void> _open(WidgetTester tester, _Engine engine) async {
  await tester.pumpWidget(
    MaterialApp(
      home: PayrollPage(service: engine.service, clock: DateTime(2026, 11, 18)),
    ),
  );
  await tester.pumpAndSettle();
}

Finder _field(String label) => find.widgetWithText(TextField, label);

Future<void> _type(WidgetTester tester, String label, String text) async {
  await tester.ensureVisible(_field(label));
  await tester.enterText(_field(label), text);
  await tester.pump();
}

Future<void> _tap(WidgetTester tester, String words) async {
  await tester.ensureVisible(find.text(words));
  await tester.pumpAndSettle();
  await tester.tap(find.text(words));
  await tester.pumpAndSettle();
}

Future<void> _rudo(WidgetTester tester) async {
  await _type(tester, 'Name', 'Rudo');
  await _type(tester, 'Gross pay', '1,000');
}

bool _enabled(WidgetTester tester, String words) =>
    tester
        .widget<ElevatedButton>(find.widgetWithText(ElevatedButton, words))
        .onPressed !=
    null;

void main() {
  test('a line of pay goes out and comes back as it was stated', () {
    const items = [
      {'name': 'Pay', 'effect': 'earning', 'amount': '1000.00'},
      {
        'name': 'Pension',
        'effect': 'deduction',
        'held_for': 'pension',
        'percent': '7.50',
        'up_to': '700.00',
      },
      {'name': 'Levy', 'effect': 'employer', 'percent': '1.00'},
    ];
    for (final item in items) {
      expect(PayItem.fromJson(item).toJson(), item);
    }
    // a line this app does not understand is not passed off as another
    expect(
      () => PayItem.fromJson({'name': 'x', 'effect': 'gift', 'amount': '1'}),
      throwsFormatException,
    );
  });

  testWidgets('nothing is taken off that nobody entered', (tester) async {
    final engine = _Engine();
    await _open(tester, engine);
    await _rudo(tester);
    await _tap(tester, 'Work out the run');

    expect(engine.bodyOf('POST pay-runs'), {
      'period': '2026-11',
      'reference': 'PAY 2026-11',
      'run_type': 'regular',
      'for_everyone': <Object>[],
      'people': [
        {
          'name': 'Rudo',
          'items': [
            {'name': 'Pay', 'effect': 'earning', 'amount': '1000.00'},
          ],
        },
      ],
    });
    // the calculator with rates of its own is not asked
    expect(engine.asked.where((one) => one.contains('calc')), isEmpty);
    expect(find.text('This payroll costs 1045.00 USD'), findsOneWidget);
    expect(
      find.text('Gross 1000.00, 200.00 off, takes home 800.00'),
      findsOneWidget,
    );
    expect(find.text('Taken off: income tax'), findsOneWidget);
    expect(find.text('Taken off: pension'), findsNothing);
  });

  testWidgets('what is entered for everybody and for one person is sent', (
    tester,
  ) async {
    final engine = _Engine();
    await _open(tester, engine);
    await _tap(tester, 'Another line for everybody');
    await _type(tester, 'What it is called', 'Social security');
    await _type(tester, 'Percent of gross pay', '4.5%');
    await _type(tester, 'On no more pay than (if there is a limit)', '700');
    await _rudo(tester);
    await _type(tester, 'Income tax (if any)', '120.50');
    await _type(tester, 'Medical aid (if any)', '0');
    await _tap(tester, 'Work out the run');

    final sent = engine.bodyOf('POST pay-runs');
    expect(sent['for_everyone'], [
      {
        'name': 'Social security',
        'effect': 'deduction',
        'held_for': 'social_security',
        'percent': '4.50',
        'up_to': '700.00',
      },
    ]);
    final person = (sent['people'] as List).single as Map<String, dynamic>;
    // nothing typed is nothing sent, and a typed 0 is an exemption that has to arrive
    expect(
      [for (final item in person['items'] as List) (item as Map)['name']],
      ['Pay', 'Income tax', 'Medical aid'],
    );
    expect((person['items'] as List).last, containsPair('amount', '0.00'));
  });

  testWidgets('a form that cannot be right is refused before it is sent', (
    tester,
  ) async {
    final engine = _Engine();
    await _open(tester, engine);
    Future<void> refused(String words) async {
      await _tap(tester, 'Work out the run');
      expect(find.text(words), findsOneWidget);
    }

    await refused(
      'Add at least one person and what they are paid, then work out the run.',
    );
    await _type(tester, 'Name', 'Rudo');
    await refused('Say what Rudo is paid, or clear their row.');
    await _type(tester, 'Gross pay', '10k');
    await refused('Rudo\'s pay is not an amount: "10k".');
    await _type(tester, 'Gross pay', '-5');
    await refused('Rudo\'s pay cannot be less than nothing.');
    await _type(tester, 'Gross pay', '1000');
    await _tap(tester, 'Another line for everybody');
    await _type(tester, 'What it is called', 'Pension');
    await refused(
      'Give Pension either a percentage or an amount, and not both.',
    );
    await _type(tester, 'Month', '2026-13');
    await refused('Say which month this payroll is for, as 2026-11.');
    expect(engine.asked.where((one) => one.startsWith('POST')), isEmpty);
  });

  testWidgets('the figures shown are approved and posted, once asked', (
    tester,
  ) async {
    final engine = _Engine();
    await _open(tester, engine);
    await _rudo(tester);
    await _tap(tester, 'Work out the run');
    await _tap(tester, 'Post it to the books');
    expect(find.text('Post the wages for 2026-11'), findsOneWidget);
    await _tap(tester, 'Not now');
    expect(engine.asked.where((one) => one.contains('run%20')), isEmpty);

    await _tap(tester, 'Post it to the books');
    await _tap(tester, 'Post it');
    expect(engine.asked.where((one) => one.contains('run%20')), [
      'POST pay-runs/run%201/approve',
      'POST pay-runs/run%201/post',
    ]);
    expect(engine.bodyOf('POST pay-runs/run%201/approve'), {'revision': 'r1'});
    expect(find.text('The books now say'), findsOneWidget);
    expect(
      find.textContaining('dated 2026-11-30. Gross wages 1000.00'),
      findsOneWidget,
    );
    expect(find.textContaining('sit in account 6250'), findsOneWidget);
    expect(_enabled(tester, 'In the books'), isFalse);
    expect(find.text('Cancel this run'), findsNothing);
  });

  testWidgets(
    'a figure changed since cannot be posted until worked out again',
    (tester) async {
      final engine = _Engine();
      await _open(tester, engine);
      await _rudo(tester);
      await _tap(tester, 'Work out the run');
      expect(_enabled(tester, 'Post it to the books'), isTrue);

      await _type(tester, 'Gross pay', '1200');
      expect(_enabled(tester, 'Post it to the books'), isFalse);
      await _tap(tester, 'Work it out again');
      expect(_enabled(tester, 'Post it to the books'), isTrue);
      // the same run, stated again, and not a second one
      expect(engine.runs, hasLength(1));
      expect(engine.bodyOf('PUT pay-runs/run%201')['revision'], 'r1');
    },
  );

  testWidgets('a run that does not add up is not offered for posting', (
    tester,
  ) async {
    final engine = _Engine()..net = '799.990000';
    await _open(tester, engine);
    await _rudo(tester);
    await _tap(tester, 'Work out the run');
    expect(_enabled(tester, 'Post it to the books'), isFalse);
    expect(
      find.text('These figures do not add up, so they will not be posted.'),
      findsOneWidget,
    );
  });

  testWidgets('a posting the books refuse says why and can be tried again', (
    tester,
  ) async {
    final engine = _Engine()..refuse['/post'] = 'November is closed.';
    await _open(tester, engine);
    await _rudo(tester);
    await _tap(tester, 'Work out the run');
    await _tap(tester, 'Post it to the books');
    await _tap(tester, 'Post it');
    expect(find.text('November is closed.'), findsOneWidget);
    expect(find.textContaining('approved, not in the books yet'), findsWidgets);

    await _tap(tester, 'Post it to the books');
    await _tap(tester, 'Post it');
    expect(find.text('The books now say'), findsOneWidget);
    final approvals = engine.asked.where((one) => one.endsWith('/approve'));
    expect(approvals, hasLength(1));
  });

  testWidgets('a run kept from before is opened with everything it held', (
    tester,
  ) async {
    final engine = _Engine();
    final overtime = <String, Object?>{
      'name': 'Overtime',
      'effect': 'earning',
      'amount': '50.00',
    };
    engine.hold(
      'NOV',
      status: 'approved',
      forEveryone: [
        {'name': 'Levy', 'effect': 'employer', 'percent': '4.50'},
      ],
      people: [
        {
          'name': 'Rudo',
          'person_id': 'staff-7',
          'items': [
            {'name': 'Pay', 'effect': 'earning', 'amount': '1000.00'},
            overtime,
          ],
        },
      ],
    );
    await _open(tester, engine);
    await _tap(tester, 'NOV');
    expect(find.textContaining('Also: Overtime, 50.00'), findsOneWidget);
    expect(_enabled(tester, 'Post it to the books'), isTrue);

    await _tap(tester, 'Work it out again');
    final sent = engine.bodyOf('PUT pay-runs/run%201');
    final person = (sent['people'] as List).single as Map<String, dynamic>;
    expect(person['person_id'], 'staff-7');
    expect((person['items'] as List).last, equals(overtime));
    expect(sent['for_everyone'], [
      {'name': 'Levy', 'effect': 'employer', 'percent': '4.50'},
    ]);
  });

  testWidgets('a month can start from the one before', (tester) async {
    final engine = _Engine()
      ..hold(
        'OCT',
        period: '2026-10',
        status: 'posted',
        people: [
          {
            'name': 'Tendai',
            'items': [
              {'name': 'Pay', 'effect': 'earning', 'amount': '900.00'},
            ],
          },
        ],
      );
    await _open(tester, engine);
    await _tap(tester, 'Start from 2026-10');
    expect(find.text('Tendai'), findsOneWidget);
    await _tap(tester, 'Work out the run');
    // October is read, and November is a run of its own
    expect(engine.runs, hasLength(2));
    expect(engine.runs['run 1']!['status'], 'posted');
    expect(engine.bodyOf('POST pay-runs')['reference'], 'PAY 2026-11');
  });

  testWidgets('a cancelled run gives up its name and keeps the form', (
    tester,
  ) async {
    final engine = _Engine();
    await _open(tester, engine);
    await _rudo(tester);
    await _tap(tester, 'Work out the run');
    await _tap(tester, 'Cancel this run');
    expect(engine.runs['run 1']!['status'], 'cancelled');
    await _tap(tester, 'Work out the run');
    expect(engine.bodyOf('POST pay-runs')['reference'], 'PAY 2026-11 (2)');
  });

  testWidgets(
    'a request repeated after its answer was lost finds the same run',
    (tester) async {
      final engine = _Engine()..loseTheAnswer = true;
      await _open(tester, engine);
      await _rudo(tester);
      await _tap(tester, 'Work out the run');
      expect(find.textContaining('The connection closed.'), findsOneWidget);
      await _tap(tester, 'Work out the run');
      expect(engine.runs, hasLength(1));
      expect(find.text('This payroll costs 1045.00 USD'), findsOneWidget);
    },
  );

  testWidgets('an extra payment says it is one', (tester) async {
    final engine = _Engine()..hold('PAY 2026-11', status: 'posted');
    await _open(tester, engine);
    await _rudo(tester);
    await _tap(tester, 'An extra payment');
    await _tap(tester, 'Work out the run');
    final sent = engine.bodyOf('POST pay-runs');
    expect(sent['run_type'], 'supplementary');
    expect(sent['reference'], 'PAY 2026-11 (2)');
  });

  test('amounts are read exactly', () {
    final run = PayrollRun.fromJson(_Engine().hold('X'));
    expect(run.cost, ExactAmount.parse('1045'));
    expect(run.addsUp, isTrue);
  });
}

// The accounting standard a Book reports under.
//
// The page names nothing until a person chooses, sends the standard tapped, offers a later edition early only when one is coming, and
// a report's line shows the engine's own words or nothing at all.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/reporting_standard/data/reporting_standard.dart';
import 'package:vimbai_mobile_client/features/reporting_standard/presentation/reporting_standard_page.dart';

const _choices = [
  {
    'standard': 'ifrs/ifrs-for-smes',
    'title': 'IFRS for SMEs Accounting Standard',
    'editions': [
      {'edition': '2015', 'applies_from': '2017-01-01'},
      {'edition': '2025', 'applies_from': '2027-01-01'},
    ],
  },
];

void main() {
  late List<http.Request> sent;

  ReportingStandardService service({required bool stated, bool fail = false}) {
    sent = [];
    return ReportingStandardService(
      client: MockClient((request) async {
        sent.add(request);
        if (fail) return http.Response('', 500);
        if (request.method == 'POST') {
          return http.Response(jsonEncode({'id': 'x'}), 200);
        }
        return http.Response(
          jsonEncode(
            stated
                ? {
                    'stated': true,
                    'standard': 'ifrs/ifrs-for-smes',
                    'edition': '2015',
                    'words':
                        'Prepared under the IFRS for SMEs Accounting Standard (2015 edition).',
                    'coming': [
                      {'edition': '2025', 'applies_from': '2027-01-01'},
                    ],
                    'standards': _choices,
                  }
                : {
                    'stated': false,
                    'note':
                        'This Book has not said which accounting standard it reports under.',
                    'standards': _choices,
                  },
          ),
          200,
        );
      }),
    );
  }

  testWidgets('nothing is chosen until a standard is tapped', (tester) async {
    tester.view.physicalSize = const Size(800, 2000);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      MaterialApp(home: ReportingStandardPage(service: service(stated: false))),
    );
    await tester.pumpAndSettle();
    expect(
      find.text(
        'This Book has not said which accounting standard it reports under.',
      ),
      findsOneWidget,
    );
    expect(find.textContaining('early'), findsNothing);
    expect(sent.any((one) => one.method == 'POST'), isFalse);
    await tester.tap(find.text('IFRS for SMEs Accounting Standard'));
    await tester.pumpAndSettle();
    final posted = sent.lastWhere((one) => one.method == 'POST');
    expect(jsonDecode(posted.body), {'standard': 'ifrs/ifrs-for-smes'});
  });

  testWidgets('a later edition already issued can be applied early', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(800, 2000);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      MaterialApp(home: ReportingStandardPage(service: service(stated: true))),
    );
    await tester.pumpAndSettle();
    expect(
      find.text(
        'The 2025 edition applies to years starting on or after 2027-01-01.',
      ),
      findsOneWidget,
    );
    await tester.tap(find.text('Apply the 2025 edition early'));
    await tester.pumpAndSettle();
    final posted = sent.lastWhere((one) => one.method == 'POST');
    expect(jsonDecode(posted.body), {
      'standard': 'ifrs/ifrs-for-smes',
      'edition': '2025',
    });
  });

  testWidgets('a report shows the engine\'s words, or nothing it cannot read', (
    tester,
  ) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: PreparedUnderLine(
            day: '2026-06-30',
            service: service(stated: true),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(
      find.text(
        'Prepared under the IFRS for SMEs Accounting Standard (2015 edition).',
      ),
      findsOneWidget,
    );
    expect(sent.single.url.query, 'date=2026-06-30');
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: PreparedUnderLine(
            day: '2026-06-30',
            service: service(stated: true, fail: true),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('prepared-under-line')), findsNothing);
  });
}

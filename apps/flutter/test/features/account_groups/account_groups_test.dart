// The groups of a Book's accounts.
//
// The page shows each group under the one above it with its total, sends a new group as typed, puts an account in the group a person
// picks, and shows a refusal in the engine's words.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:vimbai_mobile_client/features/account_groups/data/account_groups.dart';
import 'package:vimbai_mobile_client/features/account_groups/presentation/account_groups_page.dart';

void main() {
  late List<http.Request> sent;

  Future<void> open(WidgetTester tester, {String? refusal}) async {
    sent = [];
    final client = MockClient((request) async {
      sent.add(request);
      if (request.method == 'POST') {
        if (refusal != null) {
          return http.Response(jsonEncode({'error': refusal}), 422);
        }
        return http.Response(jsonEncode({'id': 'x'}), 200);
      }
      return http.Response(
        jsonEncode({
          'date': '2026-12-28',
          'groups': [
            {
              'key': 'a',
              'code': 'A',
              'name': 'Assets',
              'parent_code': null,
              'accounts': [],
              'net': '150.000000',
            },
            {
              'key': 'a1',
              'code': 'A1',
              'name': 'Current assets',
              'parent_code': 'A',
              'accounts': ['1000'],
              'net': '150.000000',
            },
          ],
          'ungrouped': [
            {'account_number': '4000', 'account_name': 'Sales'},
          ],
          'note': 'Each group counts its own accounts.',
        }),
        200,
      );
    });
    await tester.pumpWidget(
      MaterialApp(
        home: AccountGroupsPage(service: AccountGroupsService(client: client)),
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('each group shows its total and its own accounts', (
    tester,
  ) async {
    await open(tester);
    expect(find.text('A Assets'), findsOneWidget);
    expect(find.text('Total 150.000000'), findsOneWidget);
    expect(find.text('Total 150.000000. Accounts: 1000'), findsOneWidget);
    expect(find.text('4000 Sales'), findsOneWidget);
    expect(sent.any((one) => one.method == 'POST'), isFalse);
  });

  testWidgets('an account goes in the group a person picks', (tester) async {
    await open(tester);
    await tester.tap(find.text('4000 Sales'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('A1 Current assets').last);
    await tester.pumpAndSettle();
    final posted = sent.lastWhere((one) => one.method == 'POST');
    expect(posted.url.path, endsWith('/account-groups/place'));
    expect(jsonDecode(posted.body), {
      'account_number': '4000',
      'group_code': 'A1',
    });
  });

  testWidgets('a new group is sent as typed and a refusal is shown', (
    tester,
  ) async {
    await open(tester, refusal: 'Two groups cannot share the code A.');
    await tester.enterText(find.byType(TextField).first, 'A');
    await tester.enterText(find.byType(TextField).last, 'Again');
    final make = find.byType(FilledButton);
    await tester.ensureVisible(make);
    await tester.pumpAndSettle();
    await tester.tap(make);
    await tester.pumpAndSettle();
    final posted = sent.lastWhere((one) => one.method == 'POST');
    expect(jsonDecode(posted.body), {'code': 'A', 'name': 'Again'});
    expect(
      find.textContaining('Two groups cannot share the code A.'),
      findsOneWidget,
    );
  });
}

// The groups of a Book's accounts, such as "Current assets" under "Assets", and their totals on a day.
//
// The business makes its own groups and says which account is in which. The engine checks that no group sits under itself and adds
// up each group's accounts and those under it, each once. The app only asks and shows.
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:vimbai_mobile_client/app/config.dart';
import 'package:vimbai_mobile_client/core/api/session_token.dart';
import 'package:vimbai_mobile_client/features/books/data/book_context.dart';

/// A group as it stands on the day asked.
class AccountGroup {
  const AccountGroup({
    required this.key,
    required this.code,
    required this.name,
    required this.accounts,
    required this.net,
    this.parentCode,
  });

  final String key;
  final String code;
  final String name;
  final String? parentCode;

  /// The accounts placed straight in this group, not those of the groups under it.
  final List<String> accounts;

  /// Debits less credits of every account in it or under it, as the engine wrote it.
  final String net;

  factory AccountGroup.fromJson(Map<String, dynamic> json) => AccountGroup(
    key: json['key'] as String,
    code: json['code'] as String,
    name: json['name'] as String,
    parentCode: json['parent_code'] as String?,
    accounts: [
      for (final one in json['accounts'] as List? ?? const []) one as String,
    ],
    net: json['net'] as String? ?? '',
  );
}

/// An account in no group on that day.
class LooseAccount {
  const LooseAccount({required this.number, required this.name});

  final String number;
  final String name;
}

/// The groups and the accounts in none, on one day.
class GroupsOnDay {
  const GroupsOnDay({
    required this.date,
    required this.groups,
    required this.ungrouped,
    required this.note,
  });

  final String date;
  final List<AccountGroup> groups;
  final List<LooseAccount> ungrouped;
  final String note;

  /// The groups straight under the one with this code, or the top groups for null, in code order.
  List<AccountGroup> under(String? code) => [
    for (final one in groups)
      if (one.parentCode == code) one,
  ];

  factory GroupsOnDay.fromJson(Map<String, dynamic> json) => GroupsOnDay(
    date: json['date'] as String? ?? '',
    groups: [
      for (final one in json['groups'] as List? ?? const [])
        AccountGroup.fromJson(one as Map<String, dynamic>),
    ],
    ungrouped: [
      for (final one in json['ungrouped'] as List? ?? const [])
        LooseAccount(
          number: (one as Map<String, dynamic>)['account_number'] as String,
          name: one['account_name'] as String? ?? '',
        ),
    ],
    note: json['note'] as String? ?? '',
  );
}

class AccountGroupsService {
  AccountGroupsService({http.Client? client})
    : _client = client ?? http.Client();

  final http.Client _client;

  static final AccountGroupsService instance = AccountGroupsService();

  static const String _address = '${AppConfig.accountingRoute}/account-groups';

  Map<String, String> get _headers => {
    'Content-Type': 'application/json',
    if (SessionToken.or(null) != null)
      'Authorization': 'Bearer ${SessionToken.or(null)}',
    ...BookContext.instance.headers(),
  };

  Future<GroupsOnDay> read() async => GroupsOnDay.fromJson(
    _answer(await _client.get(Uri.parse(_address), headers: _headers)),
  );

  /// A new group from today, under another when its code is given.
  Future<void> make(String code, String name, {String? parentCode}) async =>
      _answer(
        await _client.post(
          Uri.parse(_address),
          headers: _headers,
          body: jsonEncode({
            'code': code,
            'name': name,
            if (parentCode != null) 'parent_code': parentCode,
          }),
        ),
      );

  /// From today the account is in this group, or in none for an empty code.
  Future<void> place(String accountNumber, String groupCode) async => _answer(
    await _client.post(
      Uri.parse('$_address/place'),
      headers: _headers,
      body: jsonEncode({
        'account_number': accountNumber,
        'group_code': groupCode,
      }),
    ),
  );

  /// The group was made by mistake and holds nothing.
  Future<void> remove(String key) async => _answer(
    await _client.delete(Uri.parse('$_address/$key'), headers: _headers),
  );

  Map<String, dynamic> _answer(http.Response answer) {
    final body = answer.body.isEmpty ? null : jsonDecode(answer.body);
    if (answer.statusCode == 200 && body is Map<String, dynamic>) return body;
    if (body is Map<String, dynamic>) {
      for (final key in ['detail', 'message', 'error']) {
        final words = body[key];
        if (words is String && words.trim().isNotEmpty) throw Exception(words);
      }
    }
    throw Exception('The engine refused this: ${answer.statusCode}.');
  }
}

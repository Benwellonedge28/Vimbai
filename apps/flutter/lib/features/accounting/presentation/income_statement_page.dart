import 'package:flutter/material.dart';
import 'package:vimbai_mobile_client/features/reporting_standard/presentation/reporting_standard_page.dart';
import 'package:vimbai_mobile_client/features/accounting/data/accounting_api_service.dart';
import 'package:vimbai_mobile_client/features/accounting/models/accounting_models.dart';
import 'package:intl/intl.dart';
import 'package:vimbai_mobile_client/core/api/amount.dart';
import 'package:vimbai_mobile_client/core/widgets/could_not_read.dart';

class IncomeStatementPage extends StatefulWidget {
  const IncomeStatementPage({super.key});

  @override
  State<IncomeStatementPage> createState() => _IncomeStatementPageState();
}

class _IncomeStatementPageState extends State<IncomeStatementPage> {
  final AccountingApiService _apiService = AccountingApiService();
  late DateTime _startDate;
  late DateTime _endDate;
  Future<IncomeStatement>? _incomeStatementFuture;

  @override
  void initState() {
    super.initState();
    _endDate = DateTime.now(); // Current date
    _startDate = DateTime(_endDate.year, _endDate.month - 3); // Last 3 months
    _fetchIncomeStatement();
  }

  Future<void> _fetchIncomeStatement() async {
    setState(() {
      _incomeStatementFuture = _apiService.getIncomeStatement(
        _startDate,
        _endDate,
      );
    });
  }

  Future<void> _selectDateRange(BuildContext context) async {
    final DateTime? pickedStartDate = await showDatePicker(
      context: context,
      initialDate: _startDate,
      firstDate: DateTime(2000),
      lastDate: DateTime(2101),
    );
    if (pickedStartDate != null) {
      final DateTime? pickedEndDate = await showDatePicker(
        context: context,
        initialDate: _endDate,
        firstDate: pickedStartDate,
        lastDate: DateTime(2101),
      );
      if (pickedEndDate != null) {
        setState(() {
          _startDate = pickedStartDate;
          _endDate = pickedEndDate;
        });
        _fetchIncomeStatement();
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Income Statement'),
        actions: [
          IconButton(
            icon: const Icon(Icons.date_range),
            onPressed: () => _selectDateRange(context),
          ),
        ],
      ),
      body: FutureBuilder<IncomeStatement>(
        future: _incomeStatementFuture,
        builder: (context, snapshot) {
          if (snapshot.connectionState == ConnectionState.waiting) {
            return const Center(child: CircularProgressIndicator());
          } else if (snapshot.hasError) {
            return CouldNotRead(
              what: 'The income statement',
              error: snapshot.error,
              onRetry: () {
                setState(() => _fetchIncomeStatement());
              },
            );
          } else if (!snapshot.hasData) {
            return const Center(child: Text('No data for Income Statement.'));
          } else {
            final statement = snapshot.data!;
            return SingleChildScrollView(
              padding: const EdgeInsets.all(16.0),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Period: ${DateFormat.yMMMd().format(statement.startDate)} - ${DateFormat.yMMMd().format(statement.endDate)}',
                    style: const TextStyle(
                      fontSize: 16,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                  const SizedBox(height: 10),
                  _buildSection(
                    'Revenues',
                    statement.revenues,
                    isRevenue: true,
                  ),
                  const SizedBox(height: 10),
                  _buildSection(
                    'Expenses',
                    statement.expenses,
                    isRevenue: false,
                  ),
                  const SizedBox(height: 20),
                  Wrap(
                    alignment: WrapAlignment.spaceBetween,
                    spacing: 24,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      const Text(
                        'Net Income',
                        style: TextStyle(
                          fontSize: 18,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                      Text(
                        statement.netIncome.toDecimalString(),
                        style: const TextStyle(
                          fontSize: 18,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                    ],
                  ),
                  PreparedUnderLine(
                    day: _endDate.toIso8601String().substring(0, 10),
                  ),
                ],
              ),
            );
          }
        },
      ),
    );
  }

  Widget _buildSection(
    String title,
    List<IncomeStatementItem> items, {
    required bool isRevenue,
  }) {
    final total = ExactAmount.sum(items.map((i) => i.amount));
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          title,
          style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
        ),
        ...items.map(
          (item) => Padding(
            padding: const EdgeInsets.only(left: 16.0, top: 4),
            child: Wrap(
              alignment: WrapAlignment.spaceBetween,
              spacing: 24,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text(item.category),
                Text(item.amount.toDecimalString()),
              ],
            ),
          ),
        ),
        const Divider(),
        Padding(
          padding: const EdgeInsets.only(left: 16.0),
          child: Wrap(
            alignment: WrapAlignment.spaceBetween,
            spacing: 24,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(
                'Total $title',
                style: const TextStyle(fontWeight: FontWeight.bold),
              ),
              Text(
                total.toDecimalString(),
                style: const TextStyle(fontWeight: FontWeight.bold),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

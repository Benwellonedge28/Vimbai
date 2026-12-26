import 'package:flutter/material.dart';

/// Room for an amount beside its label, however many digits it has.
///
/// Every digit of an amount is shown. A long one goes on to a second line inside its share of the width; it is never
/// cut, faded, or written in thousands or millions. A short one takes only the room it needs, so columns still line up
/// on the right.
class WholeAmount extends StatelessWidget {
  const WholeAmount({super.key, this.share = 0.45, required this.child});

  /// The most of the screen's width the amount may take before it wraps. Rows with several amounts give each less.
  final double share;

  final Widget child;

  @override
  Widget build(BuildContext context) => ConstrainedBox(
    constraints: BoxConstraints(
      maxWidth: MediaQuery.sizeOf(context).width * share,
    ),
    child: DefaultTextStyle.merge(textAlign: TextAlign.end, child: child),
  );
}

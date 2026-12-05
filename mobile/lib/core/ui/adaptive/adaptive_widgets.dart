import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';

/// Whether [context] should get Cupertino widgets: iOS and macOS do, every
/// other platform gets Material. Decided from `Theme.of(context).platform`.
bool usesCupertino(BuildContext context) =>
    switch (Theme.of(context).platform) {
      TargetPlatform.iOS || TargetPlatform.macOS => true,
      _ => false,
    };

/// `CupertinoSwitch` on Apple platforms, Material `Switch` elsewhere.
class AdaptiveSwitch extends StatelessWidget {
  const AdaptiveSwitch({
    super.key,
    required this.value,
    required this.onChanged,
  });

  final bool value;
  final ValueChanged<bool>? onChanged;

  @override
  Widget build(BuildContext context) {
    if (usesCupertino(context)) {
      return CupertinoSwitch(
        value: value,
        onChanged: onChanged,
        activeTrackColor: Theme.of(context).colorScheme.primary,
      );
    }
    return Switch(value: value, onChanged: onChanged);
  }
}

/// `CupertinoActivityIndicator` on Apple platforms,
/// `CircularProgressIndicator` elsewhere.
class AdaptiveProgressIndicator extends StatelessWidget {
  const AdaptiveProgressIndicator({super.key, this.semanticsLabel});

  /// Localised label read by screen readers.
  final String? semanticsLabel;

  @override
  Widget build(BuildContext context) {
    if (usesCupertino(context)) {
      final indicator = const CupertinoActivityIndicator();
      final label = semanticsLabel;
      return label == null
          ? indicator
          : Semantics(label: label, child: indicator);
    }
    return CircularProgressIndicator(semanticsLabel: semanticsLabel);
  }
}

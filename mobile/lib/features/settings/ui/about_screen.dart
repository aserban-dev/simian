import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/l10n/app_localizations.dart';
import '../../../core/ui/theme/simian_tokens.dart';
import '../domain/info_links.dart';
import 'open_link.dart';

/// About: name, version, what is pretend and what is real, support, contact
/// (FR-53). No account is needed.
class AboutScreen extends ConsumerWidget {
  const AboutScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final text = Theme.of(context).textTheme;
    final version = ref.watch(appVersionProvider).value;
    return Scaffold(
      appBar: AppBar(title: Text(l10n.aboutTitle)),
      body: SafeArea(
        top: false,
        child: ListView(
          padding: const EdgeInsets.all(SimianSpacing.s4),
          children: [
            Text(l10n.appTitle, style: text.headlineMedium),
            if (version != null) Text(l10n.aboutVersion(version)),
            const SizedBox(height: SimianSpacing.s4),
            Text(l10n.aboutPurchasesPretend),
            const SizedBox(height: SimianSpacing.s2),
            Text(l10n.aboutTipsReal),
            const SizedBox(height: SimianSpacing.s5),
            Semantics(
              header: true,
              child: Text(l10n.aboutSupportHeading, style: text.titleLarge),
            ),
            const SizedBox(height: SimianSpacing.s2),
            Text(l10n.aboutSupportBody),
            const SizedBox(height: SimianSpacing.s5),
            Semantics(
              header: true,
              child: Text(l10n.aboutContactHeading, style: text.titleLarge),
            ),
            Semantics(
              button: true,
              label: l10n.aboutContactLabel(supportEmail),
              excludeSemantics: true,
              onTap: () => _mail(context, ref),
              child: ListTile(
                contentPadding: EdgeInsets.zero,
                leading: const Icon(Icons.mail_outline),
                title: const Text(supportEmail),
                onTap: () => _mail(context, ref),
              ),
            ),
          ],
        ),
      ),
    );
  }

  void _mail(BuildContext context, WidgetRef ref) =>
      openExternalLink(context, ref, Uri(scheme: 'mailto', path: supportEmail));
}

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/currency/currency_preference.dart';
import '../../../core/l10n/app_localizations.dart';
import '../../../core/l10n/language_preference.dart';
import '../domain/info_links.dart';
import 'open_link.dart';
import 'settings_screen.dart';

/// The Profile tab: a settings list that works for guests (FR-17.AC-10):
/// language and currency (FR-29, FR-30), photo credits, privacy, about.
class ProfileScreen extends ConsumerWidget {
  const ProfileScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final language = ref.watch(appLanguageProvider);
    final currency = ref.watch(displayCurrencyProvider);
    return Scaffold(
      appBar: AppBar(title: Text(l10n.profileTitle)),
      body: SafeArea(
        top: false,
        child: ListView(
          children: [
            ListTile(
              title: Text(l10n.settingsLanguage),
              subtitle: Text(languageName(l10n, language)),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => context.push('/profile/language'),
            ),
            ListTile(
              title: Text(l10n.settingsCurrency),
              subtitle: Text(currencyName(l10n, currency)),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => context.push('/profile/currency'),
            ),
            _Row(
              icon: Icons.photo_library_outlined,
              label: l10n.photoCreditsTitle,
              onTap: () => context.go('/profile/credits'),
            ),
            _Row(
              icon: Icons.privacy_tip_outlined,
              label: l10n.privacyPolicyTitle,
              hint: l10n.openLinkHint,
              trailing: Icons.open_in_new,
              onTap: () => openExternalLink(context, ref, privacyPolicyUrl),
            ),
            _Row(
              icon: Icons.info_outline,
              label: l10n.aboutTitle,
              onTap: () => context.go('/profile/about'),
            ),
          ],
        ),
      ),
    );
  }
}

class _Row extends StatelessWidget {
  const _Row({
    required this.icon,
    required this.label,
    required this.onTap,
    this.hint,
    this.trailing = Icons.chevron_right,
  });

  final IconData icon;
  final String label;
  final String? hint;
  final IconData trailing;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => Semantics(
    button: true,
    label: label,
    hint: hint,
    excludeSemantics: true,
    onTap: onTap,
    child: ListTile(
      leading: Icon(icon),
      title: Text(label),
      trailing: Icon(trailing),
      onTap: onTap,
    ),
  );
}

import 'package:material_ui/material_ui.dart';

class ZenithTheme extends ThemeExtension<ZenithTheme> {
  final TextStyle titleLarge;
  final TextStyle titleMedium;
  final TextStyle bodyMedium;
  final TextStyle bodySmall;

  const ZenithTheme({
    required this.titleLarge,
    required this.titleMedium,
    required this.bodyMedium,
    required this.bodySmall,
  });

  @override
  ZenithTheme copyWith({
    TextStyle? titleLarge,
    TextStyle? titleMedium,
    TextStyle? bodyMedium,
    TextStyle? bodySmall,
  }) {
    return ZenithTheme(
      titleLarge: titleLarge ?? this.titleLarge,
      titleMedium: titleMedium ?? this.titleMedium,
      bodyMedium: bodyMedium ?? this.bodyMedium,
      bodySmall: bodySmall ?? this.bodySmall,
    );
  }

  @override
  ZenithTheme lerp(covariant ThemeExtension<ZenithTheme>? other, double t) {
    if (other is! ZenithTheme) return this;
    return ZenithTheme(
      titleLarge: TextStyle.lerp(titleLarge, other.titleLarge, t)!,
      titleMedium: TextStyle.lerp(titleMedium, other.titleMedium, t)!,
      bodyMedium: TextStyle.lerp(bodyMedium, other.bodyMedium, t)!,
      bodySmall: TextStyle.lerp(bodySmall, other.bodySmall, t)!,
    );
  }

  @override
  bool operator ==(Object other) {
    return other is ZenithTheme &&
        other.runtimeType == runtimeType &&
        titleLarge == other.titleLarge &&
        titleMedium == other.titleMedium &&
        bodyMedium == other.bodyMedium &&
        bodySmall == other.bodySmall;
  }

  @override
  int get hashCode =>
      Object.hash(titleLarge, titleMedium, bodyMedium, bodySmall);
}

extension ZenithThemeBuildContext on BuildContext {
  ZenithTheme get zenithTheme => Theme.of(this).extension<ZenithTheme>()!;
}

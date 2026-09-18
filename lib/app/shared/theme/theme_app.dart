import 'package:flutter/material.dart';
import 'package:google_fonts/google_fonts.dart';

abstract final class ThemeApp {
  // ============================================================
  // CORES PRINCIPAIS
  // ============================================================

  static const Color seedColor = Color(0xFF5F6368);

  static const Color primaryColor = Color(0xFF424242);

  static const Color scaffoldBackground = Color(0xFFF3F3F3);

  static const Color surface = Color(0xFFFFFFFF);

  static const Color surfaceVariant = Color(0xFFEAEAEA);

  static const Color divider = Color(0xFFD0D0D0);

  // ============================================================
  // APP BAR
  // ============================================================

  static const Color appBarBackground = Color(0xFFE7E7E7);

  static const Color appBarForeground = Color(0xFF202124);

  // ============================================================
  // TEXTOS
  // ============================================================

  static const Color textPrimary = Color(0xFF202124);

  static const Color textSecondary = Color(0xFF666666);

  static const Color textHint = Color(0xFF8A8A8A);

  static const Color labelText = Color(0xFF555555);

  // ============================================================
  // CARD
  // ============================================================

  static const Color cardBackground = Color(0xFFFFFFFF);

  static const Color cardBorder = Color(0xFFD6D6D6);

  // ============================================================
  // LIST TILE
  // ============================================================

  static const Color listTileBackground = Color(0xFFFFFFFF);

  static const Color listTileBorder = Color(0xFFD6D6D6);

  static const Color listTileIcon = Color(0xFF555555);

  static const Color listTileText = Color(0xFF202124);

  static const Color listTileSubtitle = Color(0xFF707070);

  // ============================================================
  // BUTTON
  // ============================================================

  static const Color buttonBackground = Color(0xFF424242);

  static const Color buttonForeground = Color(0xFFFFFFFF);

  // ============================================================
  // INPUT
  // ============================================================

  static const Color inputBackground = Color(0xFFFFFFFF);

  static const Color inputBorder = Color(0xFFC8C8C8);

  static const Color inputFocusedBorder = Color(0xFF606060);

  static const Color inputLabel = Color(0xFF555555);

  // ============================================================
  // TEXT BUTTON
  // ============================================================

  static const Color textButtonForeground = Color(0xFF424242);

  // ============================================================
  // STATUS
  // ============================================================

  static const Color success = Color(0xFF2E7D32);

  static const Color error = Color(0xFFC62828);

  static const Color warning = Color(0xFFEF6C00);

  // ============================================================
  // THEME DATA
  // ============================================================

  static ThemeData get themeData => ThemeData(
    useMaterial3: true,

    brightness: Brightness.light,

    colorScheme: ColorScheme.fromSeed(
      seedColor: seedColor,
      brightness: Brightness.light,
    ).copyWith(
      surface: surface,
      surfaceContainerLowest: Colors.white,
      surfaceContainerLow: Color(0xFFF8F8F8),
      surfaceContainer: Color(0xFFF1F1F1),
      surfaceContainerHigh: Color(0xFFE8E8E8),
      surfaceContainerHighest: Color(0xFFDCDCDC),

      primary: primaryColor,
      onPrimary: Colors.white,

      secondary: Color(0xFF666666),
      onSecondary: Colors.white,

      outline: divider,
      outlineVariant: Color(0xFFE0E0E0),

      error: error,
      onError: Colors.white,
    ),

    scaffoldBackgroundColor: scaffoldBackground,

    // ----------------------------------------------------------
    // APP BAR
    // ----------------------------------------------------------

    appBarTheme: AppBarTheme(
      backgroundColor: appBarBackground,
      foregroundColor: appBarForeground,

      elevation: 0,

      surfaceTintColor: Colors.transparent,

      titleTextStyle: GoogleFonts.orbitron(
        fontSize: 18,
        fontWeight: FontWeight.w600,
        color: appBarForeground,
      ),

      iconTheme: const IconThemeData(
        color: appBarForeground,
      ),
    ),

    // ----------------------------------------------------------
    // TEXT THEME
    // ----------------------------------------------------------

    textTheme: TextTheme(
      displayLarge: GoogleFonts.orbitron(
        fontSize: 32,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      displayMedium: GoogleFonts.orbitron(
        fontSize: 28,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      displaySmall: GoogleFonts.orbitron(
        fontSize: 24,
        fontWeight: FontWeight.w600,
        color: textPrimary,
      ),

      headlineLarge: GoogleFonts.orbitron(
        fontSize: 22,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      headlineMedium: GoogleFonts.orbitron(
        fontSize: 20,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      headlineSmall: GoogleFonts.orbitron(
        fontSize: 18,
        fontWeight: FontWeight.w600,
        color: textPrimary,
      ),

      titleLarge: GoogleFonts.orbitron(
        fontSize: 18,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      titleMedium: GoogleFonts.orbitron(
        fontSize: 15,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      titleSmall: GoogleFonts.orbitron(
        fontSize: 13,
        fontWeight: FontWeight.bold,
        color: textPrimary,
      ),

      bodyLarge: GoogleFonts.roboto(
        fontSize: 16,
        color: textPrimary,
      ),

      bodyMedium: GoogleFonts.roboto(
        fontSize: 14,
        color: textSecondary,
      ),

      bodySmall: GoogleFonts.roboto(
        fontSize: 12,
        color: textHint,
      ),

      labelLarge: GoogleFonts.roboto(
        fontSize: 14,
        fontWeight: FontWeight.w600,
        color: labelText,
      ),

      labelMedium: GoogleFonts.roboto(
        fontSize: 13,
        fontWeight: FontWeight.w600,
        color: labelText,
      ),

      labelSmall: GoogleFonts.roboto(
        fontSize: 11,
        fontWeight: FontWeight.w600,
        color: textSecondary,
      ),
    ),

    // ----------------------------------------------------------
    // CARD
    // ----------------------------------------------------------

    cardTheme: CardThemeData(
      color: cardBackground,

      surfaceTintColor: Colors.transparent,

      elevation: 1,

      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(8),

        side: const BorderSide(
          color: cardBorder,
          width: 1,
        ),
      ),
    ),

    // ----------------------------------------------------------
    // LIST TILE
    // ----------------------------------------------------------

    listTileTheme: ListTileThemeData(
      tileColor: listTileBackground,

      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(6),

        side: const BorderSide(
          color: listTileBorder,
          width: 1,
        ),
      ),

      iconColor: listTileIcon,

      textColor: listTileText,

      titleTextStyle: GoogleFonts.roboto(
        fontSize: 14,
        fontWeight: FontWeight.w600,
        color: listTileText,
      ),

      subtitleTextStyle: GoogleFonts.roboto(
        fontSize: 12,
        color: listTileSubtitle,
      ),

      style: ListTileStyle.list,
    ),

    // ----------------------------------------------------------
    // ELEVATED BUTTON
    // ----------------------------------------------------------

    elevatedButtonTheme: ElevatedButtonThemeData(
      style: ElevatedButton.styleFrom(
        backgroundColor: buttonBackground,

        foregroundColor: buttonForeground,

        elevation: 1,

        padding: const EdgeInsets.symmetric(
          horizontal: 18,
          vertical: 12,
        ),

        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(6),
        ),

        textStyle: GoogleFonts.roboto(
          fontSize: 14,
          fontWeight: FontWeight.w600,
        ),
      ),
    ),

    // ----------------------------------------------------------
    // INPUT
    // ----------------------------------------------------------

    inputDecorationTheme: InputDecorationTheme(
      filled: true,

      fillColor: inputBackground,

      contentPadding: const EdgeInsets.symmetric(
        horizontal: 12,
        vertical: 10,
      ),

      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(6),

        borderSide: const BorderSide(
          color: inputBorder,
        ),
      ),

      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(6),

        borderSide: const BorderSide(
          color: inputBorder,
        ),
      ),

      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(6),

        borderSide: const BorderSide(
          color: inputFocusedBorder,
          width: 2,
        ),
      ),

      labelStyle: GoogleFonts.roboto(
        color: inputLabel,
      ),

      hintStyle: GoogleFonts.roboto(
        color: textHint,
      ),
    ),

    // ----------------------------------------------------------
    // TEXT BUTTON
    // ----------------------------------------------------------

    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        foregroundColor: textButtonForeground,

        textStyle: GoogleFonts.roboto(
          fontSize: 14,
          fontWeight: FontWeight.w600,
        ),
      ),
    ),

    // ----------------------------------------------------------
    // DIVIDER
    // ----------------------------------------------------------

    dividerTheme: const DividerThemeData(
      color: divider,
      thickness: 1,
      space: 1,
    ),
  );
}
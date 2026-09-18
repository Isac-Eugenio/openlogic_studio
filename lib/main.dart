import 'package:flutter/material.dart';
import 'package:openlogic_studio/app.dart';
import 'package:openlogic_studio/app/views/main/main_model_view.dart';
import 'package:provider/provider.dart';

void main() {
  runApp(
    MultiProvider(
      providers: [ChangeNotifierProvider(create: (context) => MainModelView())],
      child: App(),
    ),
  );
}

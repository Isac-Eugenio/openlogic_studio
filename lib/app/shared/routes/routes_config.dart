import 'package:flutter/material.dart';

abstract class RouteConfig extends RouteSettings {
  final String alias;
  final String path;

  // final ModeTypeview? typeview;

  const RouteConfig(this.alias, this.path) : super(name: path);

  MaterialPageRoute route(BuildContext? context, Widget page) {
    return MaterialPageRoute(builder: (context) => page);
  }
}
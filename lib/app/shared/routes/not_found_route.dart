import 'package:flutter/material.dart';
import 'package:openlogic_studio/app/shared/routes/routes_config.dart';

class NotFoundRoute extends RouteConfig {
  const NotFoundRoute() : super("View Erro", "/not_found");

  MaterialPageRoute<dynamic> get materialPage => route(null, Scaffold());

}

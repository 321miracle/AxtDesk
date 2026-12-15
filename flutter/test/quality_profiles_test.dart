import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_hbb/common/widgets/quality_profiles.dart';
import 'package:flutter/material.dart';

void main() {
  testWidgets('high resolution preset applies bitrate and FPS together',
      (tester) async {
    double? quality;
    double? fps;
    await tester.pumpWidget(MaterialApp(
      home: Scaffold(
        body: QualityProfileButtons(
          onSelected: (profile) {
            quality = profile.quality.toDouble();
            fps = profile.fps.toDouble();
          },
        ),
      ),
    ));
    await tester.tap(find.text('60 FPS · 200%'));
    await tester.pump(const Duration(milliseconds: 1100));
    expect(quality, 200);
    expect(fps, 60);
    await tester.pumpWidget(const SizedBox.shrink());
  });
}

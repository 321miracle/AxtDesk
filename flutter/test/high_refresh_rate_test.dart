import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_hbb/consts.dart';

void main() {
  test('custom frame rate can request 144 FPS', () {
    expect(kMaxFps, greaterThanOrEqualTo(144));
    expect(kDefaultFps, 30);
    expect(kMinFps, 5);
  });
}

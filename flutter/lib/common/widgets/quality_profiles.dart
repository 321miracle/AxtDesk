import 'package:flutter/material.dart';

class QualityProfile {
  final int fps;
  final int quality;

  const QualityProfile(this.fps, this.quality);
}

const highResolutionProfiles = [
  QualityProfile(30, 200),
  QualityProfile(45, 200),
  QualityProfile(60, 200),
];

class QualityProfileButtons extends StatelessWidget {
  final ValueChanged<QualityProfile>? onSelected;

  const QualityProfileButtons({super.key, this.onSelected});

  @override
  Widget build(BuildContext context) => Padding(
        padding: const EdgeInsets.symmetric(vertical: 8),
        child: Wrap(
          spacing: 8,
          runSpacing: 4,
          children: highResolutionProfiles.map((profile) {
            return OutlinedButton(
              onPressed: onSelected == null ? null : () => onSelected!(profile),
              child: Text('${profile.fps} FPS · ${profile.quality}%'),
            );
          }).toList(),
        ),
      );
}

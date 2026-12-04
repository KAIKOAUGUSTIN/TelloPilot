# AI models

The files live in the repository so the build works without internet.

## Object detector

`efficientdet_lite0.tflite`: MediaPipe Object Detector, EfficientDet-Lite0 (int8, 320×320 input, 80 COCO classes), version 1.

- Source: <https://storage.googleapis.com/mediapipe-models/object_detector/efficientdet_lite0/int8/1/efficientdet_lite0.tflite>
- SHA-256: `0720bf247bd76e6594ea28fa9c6f7c5242be774818997dbbeffc4da460c723bb`
- License: Apache-2.0 (EfficientDet, [google/automl](https://github.com/google/automl); see `../LICENSE-mediapipe.txt`)
- Documentation: <https://ai.google.dev/edge/mediapipe/solutions/vision/object_detector>

## Gesture recognizer

`gesture_recognizer.task`: MediaPipe Gesture Recognizer (float16, version 1). It's a bundle with the hand detector and the 21 hand landmarks (`hand_landmarker.task`) and the gesture classifier (`hand_gesture_recognizer.task`). The app uses three gestures: `Victory`, `Open_Palm` and `Closed_Fist`.

- Source: <https://storage.googleapis.com/mediapipe-models/gesture_recognizer/gesture_recognizer/float16/1/gesture_recognizer.task>
- SHA-256: `97952348cf6a6a4915c2ea1496b4b37ebabc50cbbf80571435643c455f2b0482`
- License: Apache-2.0 (see `../LICENSE-mediapipe.txt`)
- Documentation: <https://ai.google.dev/edge/mediapipe/solutions/vision/gesture_recognizer>

To check:

```sh
sha256sum ui/src/ai/models/*.tflite ui/src/ai/models/*.task
```

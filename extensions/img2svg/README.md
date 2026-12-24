# img2svg Integration Extension

Advanced bitmap-to-vector tracing for FireCraft.

## Features

- **Gradient Detection**: Automatically detects smooth gradients and uses optimized SVG gradient fills
- **Path Optimization**: Reduces anchor points while preserving shape accuracy
- **Multi-pass Tracing**: Supports color quantization and layer-based tracing
- **SVG Export**: Clean, editable SVG output with proper layer structure
- **Companion App Integration**: Works with the img2svg web app for enhanced workflows

## Capabilities

- `document-read-visible`: Read bitmap pixels for tracing
- `document-write-active-layer`: Create vector paths from traced bitmaps
- `files-save`: Export traced results as SVG files

## Usage

1. Select a bitmap object on the canvas
2. Enable this extension in Extensions & Plugins
3. Use `Object > Trace Bitmap to Vector` or the Properties panel button
4. Adjust tracing options in the Properties inspector
5. Export as SVG or keep as editable vector paths

## Companion App

This extension integrates with the [img2svg](https://github.com/yourusername/img2svg) web application for:
- Batch processing multiple images
- Advanced tracing parameter tuning
- Real-time preview and comparison
- SVG optimization and minification

## Clean-room Implementation

This extension is a clean-room reimplementation inspired by bitmap tracing techniques. No Adobe code or assets were used.
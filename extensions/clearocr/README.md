# ClearOCR Integration Extension

Optical character recognition for extracting text from bitmaps in FireCraft.

## Features

- **Text Detection**: Automatically detect text regions in bitmaps
- **Editable Text Layers**: Convert detected text to editable FireCraft text objects
- **Multi-language Support**: Supports Latin, Cyrillic, and other script systems
- **Confidence Scoring**: Shows confidence levels for detected text
- **Companion App Integration**: Works with the ClearOCR web app for high-accuracy processing

## Capabilities

- `document-read-visible`: Read bitmap pixels for OCR processing
- `document-write-active-layer`: Create text objects from detected text

## Usage

1. Select a bitmap object containing text
2. Enable this extension in Extensions & Plugins
3. Use `Object > Extract Text from Bitmap` or the Properties panel button
4. Review detected text and confidence scores
5. Accept or reject individual text regions
6. Detected text becomes editable FireCraft text objects

## Companion App

This extension integrates with the [ClearOCR](https://github.com/yourusername/clearocr) web application for:
- High-accuracy OCR processing
- Batch processing multiple images
- Language model selection and tuning
- Text region editing and validation

## Clean-room Implementation

This extension is a clean-room reimplementation inspired by OCR techniques. No Adobe code or assets were used.
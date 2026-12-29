# Image Studio

Code: `src/modules/images.tsx` (interface), `src-tauri/core/src/image/mod.rs` (engine).

## Principles

1. **Originals are only read.** Every result is a new file. If the name exists, a number is added.
2. **Sizes are measured, not estimated.** After each change the picture is really encoded in memory, and that size is shown. Saving writes exactly those bytes.
3. **A target size is a limit, not a promise.** Everpane says whether it was met, and why not.
4. The file type is read from the contents, not from the name.

## Tools

| Tool | Does |
|---|---|
| Resize | 75, 50 or 25 percent, or a longest side of 3840, 1920, 1280 or 800 px. Keeps the shape, never enlarges |
| Compress | Quality, PNG compression level, target file size |
| Convert | JPG, PNG, WebP (also lossless), BMP, TIFF |
| Crop | Free or fixed shapes: 1:1, 4:3, 3:2, 16:9, 3:4, 9:16, 35 × 45. Mouse or arrow keys |
| Rotate, Flip | Steps of 90 degrees, both directions |
| Dimensions | Exact width and height, with or without keeping the shape. Print resolution (DPI) |
| Metadata | Camera details and a warning if the place is stored. Kept in the copy only if you tick it |
| Batch | Size limit, format, quality and target for many pictures, with pause and cancel |

The canvas has fit, actual size, zoom with the wheel, moving by dragging, and a before/after divider.

## Pixels, DPI and file size

These are three different things, and the interface keeps them apart:

- **Dimensions** (pixels) decide how much detail there is.
- **File size** (KB, MB) depends on dimensions, format, quality and content.
- **DPI** only tells a printer how large to print. Changing it changes neither the pixels nor the quality.

1 KB is 1,024 bytes and 1 MB is 1,024 KB, as in Windows Explorer.

## How a target size is reached

1. Encode with the chosen best quality. If it fits, finished.
2. Otherwise search for the highest quality that fits (JPG and lossy WebP).
3. If nothing fits and **Allow smaller dimensions** is ticked, reduce the dimensions step by step and keep the quality at 45 or better.
4. If it still does not fit, show the smallest result as **Above target**, with the reason.

PNG, BMP, TIFF and lossless WebP keep every pixel, so only smaller dimensions can reduce them further.

## Quality decisions

| Topic | Decision |
|---|---|
| Resizing | Lanczos3 filter |
| JPG | Progressive. Full colour detail from quality 90, otherwise reduced (4:2:0) |
| Camera rotation | Applied to the pixels, then the marker is removed, so the picture is never turned twice |
| Colour profile | Kept for RGB pictures in JPG, PNG and WebP |
| Transparency | Kept in PNG, WebP and TIFF. JPG and BMP get a white background, and a note says so |

## Limits

- Up to 120 megapixels. JPG up to 65,535 px and WebP up to 16,383 px per side.
- Results have 8 bits per channel. Pictures with 16 bits are reduced.
- The colour profile and photo details are not written to BMP and TIFF, and the DPI value only to JPG and PNG.
- HEIC, AVIF, GIF, SVG and camera raw files are not supported.
- Only the first page of a TIFF is read.
- In a batch, one picture is processed at a time to keep memory low. The encoders themselves use several processor cores.

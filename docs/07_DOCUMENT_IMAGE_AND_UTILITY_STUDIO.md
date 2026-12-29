# 07 – Document, Image, File, and Utility Studio

## 1. Purpose and principles

Provide practical everyday file tools inside LifeOS so the user does not need a separate website for common operations. Prefer local processing. Keep the module modular so heavy engines load only when needed.

All operations must protect originals, validate inputs, show progress, and clearly report output details. Do not upload private files to an external service by default.

## 2. Document Studio – PDF tools

Core operations to support where reliable:
- Merge multiple PDFs.
- Split a PDF by page ranges or individual pages.
- Extract selected pages.
- Reorder pages.
- Rotate pages.
- Delete selected pages with preview and confirmation.
- PDF to image (JPG/PNG/WebP where supported).
- Images to PDF with page size, orientation, margin, and fit options.
- Compress/optimize PDF.
- Resize page dimensions where supported.
- Add password protection/encryption where library support is secure.
- Open a password-protected PDF when the user supplies the correct password and is authorized.
- View metadata and page count.
- Extract text from text-based PDFs.

Optional/later:
- OCR for scanned PDFs.
- Page numbering, watermark, header/footer.
- Redaction tools with a verifiable permanent-redaction workflow.

Do not provide a misleading "remove password" bypass. If password removal is supported, require the correct user-provided password and process only files the user is authorized to modify.

## 3. Office document conversion

Desired conversions:
- DOCX/DOC to PDF.
- PDF to DOCX (best-effort editable conversion).
- DOCX to other supported text formats where useful.
- RTF/ODT conversion if a reliable local engine is available.

Important limitation: PDF-to-Word cannot guarantee preservation of the original layout, especially for scanned, complex, multi-column, or image-heavy PDFs. Show a quality/limitation notice and allow preview. For office conversion, evaluate a local engine such as a compatible LibreOffice headless workflow or another licensed library. Do not assume a library is redistributable or that an office suite is installed. If an external local runtime is required, explain the installation/packaging trade-off and make the feature unavailable with a clear setup path until configured.

## 4. Image Studio

Core operations:
- Resize by width/height.
- Lock/unlock aspect ratio.
- Resize by percentage.
- Crop with common aspect ratios and custom dimensions.
- Rotate and flip.
- Convert JPG/JPEG, PNG, WebP, BMP, TIFF where supported.
- Compress/optimize image file size.
- Batch resize and batch compression.
- Convert images to PDF.
- Read basic metadata such as dimensions, format, and file size.
- Compare before/after preview and output details.

### Target file-size mode
Allow a target or maximum size, for example 50 KB, 100 KB, 200 KB, 500 KB, 1 MB, or custom.

The tool should attempt to reach the target by adjusting supported encoding quality and, if permitted by the user, dimensions. Show:
- Original size and dimensions.
- Output size and dimensions.
- Format and quality settings.
- Percentage reduction/increase.
- Whether the target was reached.

Do not promise an exact target size. Some formats/content cannot achieve a desired size without unacceptable quality loss. Offer "keep dimensions" and "allow dimension reduction" modes. Preserve transparency when possible; warn if conversion to JPEG removes transparency.

### Upscaling and resolution
Separate these concepts:
- **Normal resize/upscale:** interpolation-based dimension change; no claim that missing detail is recovered.
- **AI enhancement/upscale:** optional later feature; may require significant CPU/RAM or an external model. It must never be mandatory and must not auto-run.

Support choosing output dimensions and interpolation quality. Explain that increasing pixel dimensions does not necessarily improve actual image detail.

## 5. Batch operations

- Multi-select files and folder selection where safe.
- Apply common settings to many files.
- Allow per-file overrides where useful.
- Show per-file progress and results.
- Continue on an individual file failure where safe.
- Provide a summary of succeeded, failed, and skipped files.
- Allow cancellation without corrupting completed outputs.
- Prevent name collisions with safe suffixes or a user-selected policy.

## 6. File workspace

- Recent files and recent processing jobs.
- Open file or output folder with Windows default handler.
- Show file name, type, size, path, and availability.
- Search file metadata.
- Let users select watched folders only with explicit permission.
- Do not silently scan the entire disk.
- Allow linking one file to multiple LifeOS records.
- Detect missing files and offer relinking.
- Never silently move, rename, or delete user files.

## 7. Everyday utilities

### Archive tools
- Create ZIP archives.
- Extract ZIP archives.
- Show archive contents before extraction.
- Prevent path traversal and unsafe extraction destinations.
- Ask before overwriting existing files.

### File utilities
- Batch rename with preview and undo plan.
- Duplicate finder using file size and optionally cryptographic hashes.
- File-size analyzer and largest-file view for user-selected folders.
- Safe file extension/type inspection; do not rely only on the extension.

### Text and data utilities
- Word/character/line counter.
- Case conversion and whitespace cleanup.
- Basic text diff (optional).
- JSON formatter, validator, and minifier.
- CSV viewer and basic CSV conversion/cleanup.
- QR code generator for text/URLs/contact details.
- Basic calculator and common unit conversion.

Optional/later: advanced Excel editing, spreadsheet formulas, OCR, batch watermark, background removal, and AI media tools.

## 8. User experience

Every tool should have:
- Clear input area and supported file types.
- Drag-and-drop plus browse button.
- Options relevant to that tool only.
- Output destination selector.
- Before/after preview when relevant.
- Progress, cancel, error, and success state.
- Output summary and open-folder action.
- A history of recent jobs.

Do not show disabled features as if they work. Mark planned features clearly or hide them until implemented.

## 9. File safety and reliability

- Validate file signatures/content as well as extension where feasible.
- Set configurable file-size limits and avoid loading huge files fully into memory.
- Use temporary files and atomic output replacement where practical.
- Never overwrite input by default.
- Warn before overwriting an existing output.
- Clean temporary files safely.
- Do not execute macros or embedded content.
- Treat filenames and file metadata as untrusted input.
- Prevent archive path traversal.
- Handle malformed/corrupt files without crashing the whole app.
- Avoid parsing files in the UI thread.

## 10. Processing engines and licensing

Before selecting a PDF, image, OCR, archive, or office-conversion library, verify license, Windows compatibility, current maintenance, supported formats, vulnerability history, redistribution rights, and memory use. Isolate engines behind service interfaces so a library can be replaced later. Document any external runtime requirement.

## 11. Acceptance criteria

At minimum, the implemented release must complete tested local workflows for several PDF page operations, common image resizing/conversion/compression, batch processing, ZIP create/extract, and safe output handling. Office conversions must be implemented only when a reliable engine is selected and its dependency path is clear. Unsupported formats must fail gracefully with a helpful message.

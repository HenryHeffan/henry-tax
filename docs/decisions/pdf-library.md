# Which library fills PDF forms

Task F7. The files tried were the official 2023, 2024 and 2025 Form 1040 and New York Form IT-201. Their addresses and hashes are in `forms-src/sources.json`.

**Decision:** use [`lopdf`](https://docs.rs/lopdf) 0.48 (MIT) to read and write the file, with our own code in `src/forms/pdf.rs` to fill the fields. `pdf-lib` isn't needed.

## What the forms are like

| | Form 1040 | IT-201 |
| --- | --- | --- |
| Fields | 139 to 199, named by number, such as `f1_47[0]` | 214, shown in 233 places, named by line, such as `Line47a` |
| Names from year to year | Move. Line 1a is `f1_31`, `f1_32` and `f1_47` | The same in all three years |
| XFA, a second copy of the form | Yes | No |
| Usage rights signature | Yes | No |
| Scripts | Check for XFA, and offer updates from Adobe | Check and format what is typed |
| Encryption | No | No |

- Use the archive address for every year. By December 2026 the IRS's "current" address had the 2026 Form 1040, and New York's had a page saying the form isn't ready.
- On Form 1040 the last part of a field's name isn't unique. In 2025, `c1_8[0]` is both "Single" and "Head of household". Only the full name tells them apart.

## What was tried

| Library | License | Result |
| --- | --- | --- |
| `pdfer_forms` 0.3.4 | MIT or Apache | Rejected. Asked to mark "Single", it also marked "Head of household", because it matches the last part of a name too. It left the XFA, the signature and the scripts in place, wrote all text on the left, and needs an older `lopdf` |
| `lopdf` 0.48.0 | MIT | Chosen. Reads and writes all six files, and `qpdf --check` finds no errors in the results. It doesn't fill fields, so we do |
| `pdf-lib` in JavaScript | MIT | Not tried, because a Rust option works |

`lopdf` builds for WebAssembly only with its `wasm_js` feature, which lets its encryption get random numbers from the browser. We never encrypt anything.

## What our code does

- Finds a field by its full name only. A missing field, a value that doesn't fit and a box that doesn't exist are errors.
- Draws the text itself, in the form's own font, size, color and alignment, so that it also shows in previews and in print.
- Removes the XFA, the signature and every script. Otherwise some viewers would show an empty form, refuse the file or ask to contact Adobe.
- Writes the draft notice into the page, not as a comment that a viewer can hide.

## Sizes

| | Bytes | Compressed with gzip |
| --- | --- | --- |
| Web engine without the `pdf` feature | 1,204,896 | 225,953 |
| Web engine with it | 2,436,391 | 661,578 |
| Form 1040, each year | 160,747 to 220,237 | 119,278 to 153,494 |
| IT-201, each year | 713,908 to 723,740 | 673,376 to 680,106 |

These are release builds after `wasm-bindgen`, without `wasm-opt`. The feature is off unless asked for.

The app shouldn't download the PDF part until someone asks for a PDF. The maps are inside the library. The PDFs aren't: the caller passes one in, and only the file with the recorded hash is accepted.

## Checked

- Every field in all six files was filled with its own name, read back, and checked with `qpdf --check`.
- The `city-two-jobs` case for each year was filled into both forms and drawn with `pdftoppm`. On all 18 pages, the agent that wrote this looked at each value and the line it is on.
- Tests fill the same three cases, read every field back and compare them with the answers in the cases.

## Not checked

- Adobe Acrobat, Preview on a Mac, and Firefox. None is available in the dev container.
- Whether New York accepts this fill-in form after another program fills it. Its enhanced forms, which print barcodes, were not tried.

# 163: Rust first, one library that reads

**Status:** accepted, 2026-12-27.

**Chosen:** the reading of a drawing (lines and texts of the PDF, the rules that find the sizes, the doubts) moves into one Rust library. The SolidCraft plugin, the web page and a command line tool use the same one.

**Why**

- A person wants to open a drawing in SolidCraft and get the part, without a web page in between ([#163](https://github.com/mkinney/pdf2sc/issues/163)). A SolidCraft plugin is WebAssembly and cannot run the page's JavaScript.
- Two readers in two languages would drift apart, and then the same drawing gives two answers.
- A trial showed that it can be done: a PDF reader in Rust (hayro, MIT or Apache-2.0) gave the page's own rules the same sizes on all 304 test PDFs, and SolidCraft 0.75.0 opened two PDFs through it.

**Order:** the PDF reader and the importer ([#166](https://github.com/mkinney/pdf2sc/issues/166)), then the rules for the sizes ([#167](https://github.com/mkinney/pdf2sc/issues/167)), in several pull requests. Each compares the Rust answer with the page's on all test drawings.

**What stays**

- JavaScript: buttons, painting and the camera of the page.
- Python: the tools that make test drawings and compare the result. They judge the reader, so they share no code with it.
- Scans, for now: the text reader in Rust that was tried (ocrs) invented 18 sizes on five bad scans where the page's (Tesseract) invented 1.

**Dropped:** to keep both readers for good; to run the JavaScript inside the plugin with an engine of its own; to rewrite the Python tools.

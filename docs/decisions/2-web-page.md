## #2 - The web page

**Decided.**
- **Where.** A static page at https://mkinney.github.io/pdf2sc/, built and deployed as the one of [nc2sc](https://github.com/mkinney/nc2sc/blob/main/docs/decisions/23-web-page.md) is: a pull request builds and tests it, only a push to `main` deploys it.
- **Private data.** The drawing is never sent anywhere. The page loads all its parts first, also the example and the decoders for scans. Then it adds a second security policy that allows no connection at all, not even to its own site, and that nothing can take back. The worker that reads the drawing inherits it. The tests check that no request goes out after loading, and that one is refused from the page and from a worker. The page stores nothing.
- **pdf.js** (Mozilla, Apache-2.0) draws PDF pages. The build downloads one named release from the npm registry, checks its SHA-512, takes only the files that are needed, unchanged, and puts all their licences into `licences.txt`. The part that could run scripts of a PDF is not in the page.
- **Hostile drawings.** Reading and painting happen in a worker. When one step of it takes longer than 30 seconds, the page ends it and says so; the page itself stays awake. Caps: 32 MB, 100 pages, 64 million pixels, also for a picture inside a PDF. The page says when pdf.js leaves something out.
- **No silent guess.** The unit has no default. `1,250` is refused with both ways to write it. A number that cannot be read is kept as missing.
- **When number and marks do not fit.** They may be apart by 2 percent of the value (paper and scans stretch) or 0.2 percent of the page's longer side (how well a hand sets a point), whichever is more; an angle by 1 degree or the same slip of the hand on its shorter side. These are choices of ours, not from a standard. They only decide when the page speaks up; they never change a value. The trial (#1) can show better ones.

**Why.** Old drawings are often private or under copyright. A page that cannot send them can be used for them.

**Dropped.**
- pdf.js in the repository: 2 MB that no review reads. The checksum fixes the same bytes.
- A window or tab for each step: the drawing stays in sight in all three.

**Known gaps.** GitHub Pages cannot send headers, so the policies are in `<meta>` tags; there `frame-ancestors` has no effect, and another site can put the page in a frame. The policy allows scripts from `blob:` addresses, which only a script of the page can make: the worker needs them, so that it can start again without a request. Color filters inside a PDF are not applied. With keys alone a point that is set cannot be moved, only set again. The tests run in Chrome only.

**Cost to change.** The page has no framework; another reader of PDFs would replace one file, `web/page/drawing-worker.js`.

## #62 - A thread without a drill gets the usual one, and what else is assumed

**Proposed** in the pull request that adds this file. That a tap drill may be assumed, from a published table, was said in [this comment](https://github.com/mkinney/pdf2sc/issues/62#issuecomment-8116486168).

**Why.** Shop drawings write `4X #4-40 UNC-2B THRU` and no drill. Until now such a hole was a diameter without a size, and the whole part was refused.

**The table** is in [thread_table.rs](../../plugin/src/build/thread_table.rs): 20 inch threads from #0-80 to 1/2-20, 18 metric ones from M1.6 to M14.
- **From two public charts, read on 2026-12-27:** [Drill and Tap Chart](https://medesign.seas.upenn.edu/index.php/Guides.TapDrillChart), University of Pennsylvania, and [Tap & Drill Chart](https://web.mae.ufl.edu/designlab/Lab%20Assignments/EML2322L%20Tap%20Drill%20Chart.pdf), LittleMachineShop.com, pages 1 and 2.
- **Only what stands in both, with the same drill.** 10-24 is #25 in one chart and #22 in the other, so it is a question.
- **The columns for 75 % of the thread.** The second chart also has a column for 50 % and recommends it for steel. A person who wants that changes the size.
- **Charts differ.** A [third one](https://tameson.com/pages/tap-drill-chart) has 0.1 mm less for M8x1.25, M10x1.25, M12x1.75 and M14x2. For a drill that is no fault, but it is one more reason to show the number.
- `M8` without a pitch is the coarse one ([ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread)).

**Shown and changeable.**
- The panel says "Assumed", the thread, the drill and where it is from, before the part is built. The result says it again, and so does the comment of the parameter.
- A drill in the note wins, also for a thread that is not in the table. So does one that the person changed in the design before building: the part gets it and is compared with it.
- **A drill has to fit its thread:** wider than the core, narrower than the outside. The core is the outside less 1.082532 pitches, and a numbered size has an outside of 0.060 in and 0.013 in more for each number ([Unified Thread Standard](https://en.wikipedia.org/wiki/Unified_Thread_Standard), [ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread)). Another number in the note is a question. In the design it is the choice of the person: the part gets it, and the panel and the result say that it does not fit.
- **The hole on the drawing has to be one of that thread:** drawn at the drill, the core or the outside. The builder compares them when it chooses the holes, by the scale in the file or else by the longest size, and again after building. A hole of another size is refused. It may be 2 % smaller than the core or larger than the outside, the share that a size and its marks may differ ([#2](2-web-page.md)). That is a share of the hole and not a length on the paper, which would be much on the part at 1:5.
- **A hole that has its size already** and fits the thread as well, beside an open one that fits it: which one is meant is a question. When no open hole fits, the note is the one of the hole with the size.
- **How many:** `4X` or `4-` before the thread (`4-1/4-20`) in the text of the note counts when the file has the note once, and that is said. Two different numbers are a question, and so is `1-1/4-20`, which can be a thread of 1 1/4 inches.
- **A question, never an assumption:** a thread that is not in the table and has no drill, until the person says yes to [its drawn hole](#a-thread-that-no-table-has), a thread that is not said to go through and that no view shows [going through](102-one-part-of-a-sheet.md), another word in the note (`HELICOIL`), a thread that fits no group of equal holes or more than one.
- The thread is not cut. The hole has the size of the drill and carries the name of the thread.

### A thread that no table has

**Proposed** in [#248](https://github.com/mkinney/pdf2sc/pull/248). It replaces the first line under "Dropped" for these threads only. The owner has decided since that [a diameter may be measured when the scale is sure, always marked "check this"](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8171675093). That this holds for the hole of a thread too is how this file reads it.

- **When:** neither the note nor our table has a drill, such as `M16` or `#10-24`, and exactly one group of equal holes fits the thread and the count of the note.
- **What:** the hole as it is drawn, by [the rules for measuring](201-assumed.md) and only after the yes to [the list of missing sizes](201-asked.md). It says "check this:", and "Assumed" says that neither the drawing nor a table of ours has this drill.
- **How wide it can be:** from the core of the thread to 2 % less than its outside. When nobody says the pitch, from 0.75 of the outside: no thread in our table goes deeper.
- **Drawn at its outside** it stays a question, because the outside is no drill. Drawn at its core, the hole comes out a little smaller than a drill would make it. The drawing does not say which of the two it shows, so the person has to look.
- A thread in the table still gets the drill of the table, and a drill in the note still wins.

### A note at one of several equal holes

**Proposed** in the pull request that adds this part ([#201](https://github.com/mkinney/pdf2sc/issues/201)). A note such as `M6 THRU` without a count, when no single hole fits it and exactly one group of equal holes does, is taken for all of them, as [a size at one of several equal rounds](201-assumed.md) is. It is marked "is it for all 4 equal rounds?". The scale has to be known. `1X` or any other count in the note is kept, and so is the question when the holes are drawn in two widths of line, or when a second group fits.

**Other things that are taken for granted, and said the same way.**
- `TYP` at a round counts for the equal rounds of its view that have no size of their own.
- A round without a place on the drawing goes to the only group of rounds that it fits. The scale of the paper says which one, never how large it is; on a sheet without a scale, the longest size gives it.
- A size for reference is left out. Only a round without another size is made with it, or a place that no other size gives, and that is said.

**What belongs to the sheet.** The frame, what touches it or lies outside of it, and lines that enclose nothing are no views, also when they are as wide as the outlines. They are counted and said. A frame is taken for one only when lines run along all four edges of the page and every mark of a size is inside. If a part is ever taken for a frame, its sizes have no lines, and it is refused.

**Dropped.**
- To take the diameter from the paper. (Replaced for [threads that no table has](#a-thread-that-no-table-has).) A drawing shows a tapped hole at its drill, its core or its outside, and the paper is not true enough for any of them.
- A rule in place of a table (the major diameter less the pitch). Both charts have numbers that differ from it, such as .0890 for #4-40, where it gives .0870.

**Known gaps.** The drawn hole of a thread that no table has, in a turned part. Threads with a depth, pipe threads, threaded holes beside a view without a circle, and a depth that stands at a dimension line of its own.

**Cost to change.** One row of a table for each thread.

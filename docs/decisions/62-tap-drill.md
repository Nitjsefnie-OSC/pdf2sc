## #62 - A thread without a drill gets the usual one, and what else is assumed

**Proposed** in the pull request that adds this file. That a tap drill may be assumed, from a published table, was said in [this comment](https://github.com/mkinney/pdf2sc/issues/62#issuecomment-8116486168).

**Why.** Shop drawings write `4X #4-40 UNC-2B THRU` and no drill. Until now such a hole was a diameter without a size, and the whole part was refused.

**The table** is in [threads.rs](../../plugin/src/build/threads.rs): 20 inch threads from #0-80 to 1/2-20, 18 metric ones from M1.6 to M14.
- **From two public charts, read on 2026-12-27:** [Drill and Tap Chart](https://medesign.seas.upenn.edu/index.php/Guides.TapDrillChart), University of Pennsylvania, and [Tap & Drill Chart](https://web.mae.ufl.edu/designlab/Lab%20Assignments/EML2322L%20Tap%20Drill%20Chart.pdf), LittleMachineShop.com, pages 1 and 2.
- **Only what stands in both, with the same drill.** 10-24 is #25 in one chart and #22 in the other, so it is a question.
- **The columns for 75 % of the thread.** The second chart also has a column for 50 % and recommends it for steel. A person who wants that changes the size.
- **Charts differ.** A [third one](https://tameson.com/pages/tap-drill-chart) has 0.1 mm less for M8x1.25, M10x1.25, M12x1.75 and M14x2. For a drill that is no fault, but it is one more reason to show the number.
- `M8` without a pitch is the coarse one ([ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread)).

**Shown and changeable.**
- The panel says "Assumed", the thread, the drill and where it is from, before the part is built. The result says it again, and so does the comment of the parameter.
- A drill in the note wins. So does one that the person changed in the design before building: the part gets it and is compared with it.
- **A question, never an assumption:** a thread that is not in the table, a thread that is not said to go through, another word in the note (`HELICOIL`), a thread that fits no group of equal holes or more than one.
- The thread is not cut. The hole has the size of the drill and carries the name of the thread.

**Other things that are taken for granted, and said the same way.**
- `TYP` at a round counts for the equal rounds of its view that have no size of their own.
- A round without a place on the drawing goes to the only group of rounds that it fits. The scale of the paper says which one, never how large it is.
- A size for reference is left out. Only a round without another size is made with it.

**What belongs to the sheet.** The frame, what touches it or lies outside of it, and lines that enclose nothing are no views, also when they are as wide as the outlines. They are counted and said. A frame is taken for one only when lines run along all four edges of the page and every mark of a size is inside. If a part is ever taken for a frame, its sizes have no lines, and it is refused.

**Dropped.**
- To take the diameter from the paper. A drawing shows a tapped hole at its drill, its core or its outside, and the paper is not true enough for any of them.
- A rule in place of a table (the major diameter less the pitch). Both charts have numbers that differ from it, such as .0890 for #4-40, where it gives .0870.

**Known gaps.** Threads with a depth, pipe threads, threaded holes beside a view without a circle, and a depth that stands at a dimension line of its own.

**Cost to change.** One row of a table for each thread.

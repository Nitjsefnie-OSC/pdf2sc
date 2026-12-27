## #31 - From a clean picture of a flat outline to the part

**Proposed** in the pull request that adds this file.

**What is taken without a look at each size.** This changes what decision 5 says for scans, for one kind of picture only: a clean screenshot with one closed outline of straight edges.
- A size is **Read** when its letters are clear, it fits the length of its line by the scale that the other sizes give, and it does not disagree with what follows from the others.
- A size is **Worked out** when the others give it. The list says how, in one line: `80 = 12 + 44 + 33.94 x cos 45°`. That also holds for a number that nobody can read.
- Everything else is asked, one question at a time, with its piece of the picture: letters that can be two numbers, a number that does not fit its line, sizes that do not add up, a corner that no size fixes, a text with a digit that belongs to no line. A length that was only measured in the picture is said as "about", and never taken by itself.
- The person sees all sizes in one list and on the drawing, and presses "All right" once. That press confirms them all. Only then is there a file.
- No picture says the unit or the thickness. Millimeters are chosen at the start, and the page says that the drawing does not name them. The thickness is empty and has to be typed.

**Where the page leaves it to the other reader.** A round, a hole, a gap in the outline, more than one outline, too few sizes that agree about the scale, a PDF. Then all is as in decision 5: each size needs a look, and no part comes from a picture.

**The corners come from the sizes, never from the pixels.** The picture says which edge a size belongs to, and on which side a corner lies. The page works the corners out to show them; the plugin works them out again, as formulas of the parameters, and refuses what does not add up. What the picture shows more than a little differently is said.

**The file.** Version 2 of [the format](../format.md) as it is. The outline is one group of lines, its corners exactly on the ends of the sizes. The thickness is a length without a place, with the name `thickness`: that name makes the plugin take the file as a flat part. A worked-out number that could not be read is a note and no size.

**The outline is always in the file.** The part cannot be built without it. So who has the file sees the shape of the part.

**A STEP file from the page, without a server: yes, it can be done** for these parts. Tried on the plate of the tests: a program of about 60 lines, without a CAD kernel and without a package, wrote the solved corners and the thickness as a STEP file of 301 entries. SolidCraft 0.68.0 opened it without a warning: one closed body, 10 faces, 36,820 mm³, the same as by hand. A STEP file is text, so the browser can write it.
- It is not in the page yet: the owner decides whether it comes, and it needs a review and tests of its own.
- It would hold the finished shape, without parameters: to change a size, the person comes back to the page. The plugin stays the way to a part with sizes that can be changed.
- Only one program has opened the file so far. Others have to be tried before the page offers it.
- Holes and round corners are possible in the same way, with circles and cylinders. Parts from several views need a CAD kernel, which the page does not have. The common free one, Open CASCADE, is LGPL, which AGENTS.md rules out.

**Dropped.**
- Asking for each size, as on a scan: the first real person asked why, and was right.
- A scale that the person sets: ten sizes say it better than one.
- Filling a missing length with the measured one: that is a guess, also when it is a good one.

**Cost to change.** Small for the page. The name `thickness` stands in files that people keep, so the plugin has to go on reading it.

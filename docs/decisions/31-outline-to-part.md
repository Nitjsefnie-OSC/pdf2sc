## #31 - From a clean picture of a flat outline to the part

**Proposed** in the pull request that adds this file.

**One reader.** The page finds the numbers, lines and circles of a picture with the reader of [decision 5](5-scans.md), and that decision holds here without a change: each size keeps its mark and needs a look of its own, and the page asks which way is up when no word proves it. What is new comes after it: whether the thick lines are one flat part, which edge or hole each size measures, and what is still open.

**What becomes a part.** One closed outline of straight edges, with whole round holes that go through. The page declines everything else and says why: a round corner or a slot, a ring in a ring, a gap in the outline, a second outline, a picture that does not lie straight. Then it goes on as with every other scan.

**No part before every question is answered.** The button for the file is not there while one is open. The page asks, one question at a time:
- each size that was read: "Is this 4x Ø9 mm?", with its piece of the picture;
- a number that does not fit its line, sizes that do not add up, a place that no size gives. A length that was only measured in the picture is said as "about", and never taken by itself;
- a hole without a size, or a count that is not the number of equal circles;
- whether a hole goes through, when the drawing does not say it. "No" ends in marking by hand: one view shows no depth;
- whether holes, or edges, stand in line, when they do in the picture and no size says it;
- a line, a spot or a text inside the outline that belongs to no size. It can be a step, a pocket, a bend or a thread;
- a size with which the part looks different from the picture;
- a word beside a hole that the plugin would refuse, such as `M6` or `C2`: the page and the plugin go by the same rules.

**Nothing that the person said gets lost.** A number that is typed and not taken stops the next step. Each answer that is no row of the list stands below it and can be taken back. A size that the person took away is a note in the file, and the plugin names it. The list belongs to one drawing, as it lay when it was read: with another drawing there is no way back to it. A tolerance stays when only its number is corrected, until another one or ±0 is typed.

**The list and the steps by hand.** A size that was confirmed or corrected by hand after the list was left goes into the list, and the page says so. The newer correction wins, but only for what it changed: a tolerance or a count that was corrected in the list stays when only the number is changed by hand (#150). When the list has a corrected number and the old one was then confirmed by hand, also with a new tolerance or count, it is asked again, with all else that both have said. A size is the same one when its number stands at the same place, so a drawing that was turned and turned back does not mix them up, also when the proposals are taken away then. The answers in the list stay while the person marks by hand; the page asks before another drawing takes them away, also when the work by hand is saved, since that file does not hold them. What the list cannot hold, such as an added or deleted size, other words or a moved mark, is named, and the person decides before the list is shown; the work by hand then still counts as not saved.

**What no picture says.** The thickness is empty and has to be typed. The unit is filled in with its reason ([decision 30](30-unit.md)), and it stands beside the thickness, before the button.

**What follows is worked out**, and the list says how: `80 = 12 + 44 + 33.94 x cos 45°`. That also holds for a number that nobody can read. It needs no look, because it hangs only on sizes that had one.

**The scale is not asked here.** Decision 5 asks for it because marks are measured with it. Here no size of the part comes from it: the file gets it from the longest size that the person has confirmed.

**The corners and the holes come from the sizes, never from the pixels.** The picture says which edge or hole a size belongs to, and on which side it lies. The page works the places out to show them; the plugin works them out again, as formulas of the parameters, and refuses what does not add up. What the picture shows more than a little differently is said.

**The file.** Version 2 of [the format](../format.md) as it is. The outline and its holes are one group of lines, the corners exactly on the ends of the sizes. The thickness is a length without a place, with the name `thickness`: that name makes the plugin take the file as a flat part. When the person says that a hole goes through, `THRU` stands in its words. A worked-out number that could not be read is a note and no size.

**The outline is always in the file.** The part cannot be built without it. So who has the file sees the shape of the part.

## Open: one press for the whole list

**Proposed, and off.** Nothing in the page does this. It needs a decision of the owner, because it would change decision 5 for one kind of picture.

- **What it would be.** On a clean picture, a size whose letters are clear, that fits the length of its line by the scale of the other sizes, and that does not disagree with what follows from the others, would need no look of its own. One press would confirm all of these. Everything else would be asked as now.
- **For it.** The plate of the tests has ten sizes, so ten presses. In the tests a digit that is a little off is always asked about, because it does not fit its line or the others.
- **Against it.** A size that nothing repeats has only its line as a witness. A wrong digit that changes little, such as 33.94 and 33.99, fits the line as well. The pictures of the tests are painted by us, with one kind of letters: they do not show how often that happens on others.
- **What would decide it.** Pictures from several CAD programs, with the number of wrong sizes that pass all three checks.

## A STEP file from the page

**It can be done without a server** for these parts, and it is not in the page: the owner decides whether it comes. Tried on the plate of the tests: a program of about 60 lines, without a CAD kernel and without a package, wrote the solved corners and the thickness as a STEP file of 301 entries. SolidCraft 0.68.0 opened it without a warning: one closed body, 10 faces, 36,820 mm³, the same as by hand.
- It would hold the finished shape, without parameters: to change a size, the person comes back to the page. The plugin stays the way to a part with sizes that can be changed.
- Only one program has opened the file so far. Others have to be tried before the page offers it.
- Parts from several views need a CAD kernel, which the page does not have. The common free one, Open CASCADE, is LGPL, which AGENTS.md rules out.

**Dropped.**
- A second reader only for such pictures, which this pull request had at first: two readers would say two things about one picture.
- Filling a missing length with the measured one: that is a guess, also when it is a good one.
- Taking a hole without `THRU` as one that goes through, or holes that look aligned as aligned, without a word.

**Not done: a list from a saved file.** Opened again, the file of a flat part goes through the steps by hand, where each size can be changed. The list would start from a new reading, without the saved answers, and the page says so and asks first.

**Cost to change.** Small for the page. The name `thickness` stands in files that people keep, so the plugin has to go on reading it.

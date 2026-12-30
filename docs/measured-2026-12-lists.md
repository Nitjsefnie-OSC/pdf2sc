# The lists behind the measurement of December 2026

They belong to [measured-2026-12.md](measured-2026-12.md), are written by the scripts in `tools/measure/`, and are about `main` at `cd47cfaf`. Line numbers are those of that commit.

## What no test reaches

After the Rust tests, the charts and the made-up sheets. Pieces of three lines and more, in the slices and the road. "Function": the whole function never ran. "Guard": the piece gives up (`return`, `None`, `Err`). "Rule": the rest. A machine sorted them by their first line.

| slice | file:line | lines | kind | first line |
|---|---|---|---|---|
| 1 | reader/src/upright.rs:171 | 15 | rule | `let corners = [` |
| 1 | reader/src/shapes.rs:194 | 12 | rule | `let cut = first + 1;` |
| 1 | reader/src/pen.rs:21 | 7 | function | `pub(crate) fn of_box(width: f64) -> Self {` |
| 1 | reader/src/picture.rs:44 | 5 | function | `pub fn packed(self) -> Option<Picture> {` |
| 1 | reader/src/unpack.rs:121 | 5 | rule | `let [a, b] = [lzw(&data, room, true)?, lzw(&data, room, false)?];` |
| 1 | reader/src/comments.rs:23 | 4 | rule | `let (pairs, _) = rest.as_chunks::<2>();` |
| 1 | reader/src/packed.rs:24 | 4 | rule | `b"CCITTFaxDecode" \| b"CCF" => Filter::CcittFaxDecode,` |
| 1 | reader/src/unpack.rs:99 | 3 | rule | `let kept = ascii_85(&data);` |
| 2 | reader/src/sizes/guard.rs:300 | 5 | rule | `let both = alone.swap_remove(i).with(heap);` |
| 2 | reader/src/own_letters.rs:74 | 3 | function | `fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {` |
| 2 | reader/src/own_letters.rs:78 | 3 | function | `fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {` |
| 2 | reader/src/sizes/letters.rs:17 | 3 | rule | `'⅛' => "1/8",` |
| 3 | reader/src/sizes/notes.rs:185 | 23 | rule | `let here = arrows.tips.within(around(p, 40.0)).into_iter();` |
| 3 | reader/src/sizes/callouts.rs:110 | 7 | rule | `let first = &self.runs[host];` |
| 3 | reader/src/sizes/callouts.rs:147 | 7 | rule | `}` |
| 3 | reader/src/sizes/title.rs:340 | 6 | rule | `for i in (0..runs.len()).filter(\|i\| sheet.others[*i].is_some() && short(i)) {` |
| 3 | reader/src/sizes/slanted.rs:42 | 4 | rule | `if a[i] < low[i] \|\| a[i] > high[i] {` |
| 3 | reader/src/sizes/level.rs:167 | 3 | rule | `&& SIZE.is(&o.text)` |
| 3 | reader/src/sizes/phrases.rs:120 | 3 | rule | `&& !words` |
| 3 | reader/src/sizes/stack.rs:31 | 3 | rule | `&& l.iter().all(\|p\| (p[1] - end[1]).abs() < 0.3)` |
| 4 | reader/src/sizes/limits.rs:142 | 16 | function | `fn others(&self, line: &Level, up: usize, down: usize, usual: f64) -> Vec<usize> {` |
| 4 | reader/src/sizes/limits.rs:194 | 13 | rule | `}` |
| 4 | reader/src/sizes/limits.rs:115 | 11 | function | `fn mark(&mut self, list: &[usize]) {` |
| 4 | reader/src/sizes/limits.rs:131 | 9 | function | `fn stands(&self, n: usize, line: &Level, usual: f64) -> bool {` |
| 4 | reader/src/sizes/lost.rs:22 | 8 | rule | `let ([x, y], h) = (t.at, t.height);` |
| 4 | reader/src/sizes/limits.rs:211 | 7 | rule | `if even \|\| own > -0.15 {` |
| 4 | reader/src/sizes/measure.rs:290 | 4 | rule | `parsed = None;` |
| 4 | reader/src/sizes/statement.rs:95 | 4 | rule | `upper: f(read.upper),` |
| 4 | reader/src/sizes/second.rs:116 | 3 | rule | `read.doubt(Doubt::MaybeCount(text.clone()));` |
| 4 | reader/src/sizes/words.rs:210 | 3 | rule | `for read in &mut out {` |
| 4 | reader/src/sizes/words.rs:228 | 3 | rule | `if Some(&doubt) != screw.range.as_ref() {` |
| 4 | reader/src/sizes/words.rs:352 | 3 | rule | `let known = NO_LETTERS.is(&text);` |
| 5 | plugin/src/build/enlarged.rs:236 | 5 | rule | `ends.iter_mut().for_each(go);` |
| 5 | plugin/src/build/broken.rs:113 | 4 | rule | `let same = (0..2).all(\|i\| near(more.ends[i], first.ends[i], 1.0));` |
| 5 | plugin/src/build/dashes.rs:310 | 4 | rule | `_ => row.strokes.iter().for_each(\|n\| {` |
| 5 | plugin/src/build/outer.rs:114 | 3 | function | `fn open_outline(view: &View) -> super::Stop {` |
| 6 | reader/src/sizes/levels.rs:121 | 12 | function | `pub fn chained(ground: &Ground, y: f64, a: &Run, b: &Run) -> bool {` |
| 6 | reader/src/sizes/strip.rs:205 | 12 | rule | `[false, true].into_iter().all(\|end\| {` |
| 6 | reader/src/sizes/leaders.rs:105 | 8 | rule | `let here = ends.within(around(a.tip, 1.0)).into_iter();` |
| 6 | reader/src/sizes/bare.rs:52 | 6 | rule | `&& !self.done.keys().map(\|i\| &self.items[*i].run).any(\|r\| {` |
| 6 | reader/src/sizes/stepped.rs:246 | 5 | rule | `a != b` |
| 6 | reader/src/sizes/strip.rs:222 | 5 | rule | `!a.end` |
| 6 | reader/src/sizes/levels.rs:114 | 4 | function | `pub fn split(ground: &Ground, up: &Run, down: &Run) -> bool {` |
| 6 | reader/src/sizes/stepped.rs:70 | 4 | rule | `Shape::Arc(i) => ground.arcs[i]` |
| 6 | reader/src/sizes/levels.rs:23 | 3 | function | `pub fn is_same(&self, o: &Self) -> bool {` |
| 7 | reader/src/sizes/assign.rs:141 | 3 | rule | `&& let Some(mine) = done.get_mut(item)` |
| 8 | plugin/importer/src/unit.rs:209 | 3 | guard | `return Err(Why::new(format!(` |
| 9 | plugin/src/build/corners.rs:234 | 22 | function | `fn two_rounds(&self, p: P, before: &Arc, after: &Arc) -> Res<Option<Spot>> {` |
| 9 | plugin/src/build/steps.rs:291 | 16 | function | `pub fn filled(args: &Value, name: &dyn Fn(usize) -> String, made: &Made) -> Value {` |
| 9 | plugin/src/build/steps.rs:265 | 15 | function | `pub fn take(&mut self, command: &str, reply: &Value) {` |
| 9 | plugin/src/build/net.rs:68 | 8 | function | `fn leg(&self, other: &Known) -> Option<Known> {` |
| 9 | plugin/src/build/net.rs:300 | 7 | rule | `(Some(t), Some(l), ..) => [` |
| 9 | plugin/src/build/turned.rs:388 | 6 | rule | `let name = format!("inner groove {}", n + 1);` |
| 9 | plugin/src/build/steps.rs:283 | 5 | function | `fn curve(&self, text: &str) -> Option<String> {` |
| 9 | plugin/src/build/turned.rs:35 | 5 | rule | `}` |
| 9 | plugin/src/build/diameters.rs:283 | 4 | guard | `continue;` |
| 9 | plugin/src/build/prism.rs:262 | 4 | guard | `return Err(stop(` |
| 9 | plugin/src/build/corners.rs:198 | 3 | rule | `Some(o) => {` |
| 9 | plugin/src/build/flat.rs:292 | 3 | rule | `let name = s.0.name();` |
| 9 | plugin/src/build/net.rs:52 | 3 | rule | `Trig::Cos => self.slack + (long * a.sin()).abs() * by,` |
| 9 | plugin/src/build/net.rs:59 | 3 | rule | `Trig::Cos => self.num.by(&format!("* cos({degrees})"), a.cos()),` |
| 9 | plugin/src/build/turned.rs:209 | 3 | rule | `}` |
| 9 | plugin/src/build/turned.rs:275 | 3 | rule | `let [first, last] = ends;` |
| 10 | plugin/src/build/windows.rs:290 | 26 | function | `fn places_along(` |
| 10 | plugin/src/build/side_walls.rs:124 | 6 | rule | `near(place_on(&views[o.view], o.across_k, o.middle).1, pos, 0.6) && near(o.r, p.r, 0.5)` |
| 10 | plugin/src/build/bolt_circle.rs:172 | 5 | rule | `told.push(format!(` |
| 10 | plugin/src/build/explain.rs:125 | 5 | rule | `let off = (t.middle[side_k] - a[k]).abs();` |
| 10 | plugin/src/build/side_drill.rs:198 | 5 | rule | `let called = match role {` |
| 10 | plugin/src/build/windows.rs:233 | 5 | rule | `let axis = runs(w.role)[1 - k].0;` |
| 10 | plugin/src/build/side_drill.rs:126 | 3 | guard | `return Err(stop("a counterbore without the hole in it", &given.name()));` |
| 10b | plugin/importer/src/answers.rs:124 | 6 | rule | `for i in sizes_in(text) {` |
| 11 | plugin/src/build/look_ask.rs:20 | 23 | function | `pub fn questions(sheet: &Sheet, place: &Place) -> Vec<Value> {` |
| 11 | plugin/importer/src/path.rs:98 | 17 | function | `pub fn changes(&self, is: &dyn Fn(P3) -> bool) -> Vec<f64> {` |
| 11 | plugin/src/build/sheet.rs:48 | 17 | function | `fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {` |
| 11 | plugin/importer/src/meet.rs:146 | 16 | rule | `axis,` |
| 11 | plugin/importer/src/surfaces.rs:220 | 10 | rule | `axis: a,` |
| 11 | plugin/src/build/look_odd.rs:77 | 6 | rule | `let over = \|ends: &[f64; 2]\| ends[0].min(ends[1]) <= at && at <= ends[0].max(ends[1]);` |
| 11 | plugin/importer/src/surfaces.rs:185 | 4 | rule | `axis,` |
| 11 | plugin/importer/src/surfaces.rs:192 | 4 | rule | `let [a, b] = others(axis);` |
| 11 | plugin/src/build/look_thread.rs:101 | 4 | guard | `return Err(format!(` |
| 11 | plugin/src/build/look_hidden.rs:70 | 3 | guard | `None => [line.0, line.1]` |
| 12 | plugin/importer/src/ask.rs:86 | 10 | rule | `Doubt::CrossedBar => "is it a fraction?",` |
| 12 | plugin/importer/src/ask.rs:102 | 8 | rule | `Doubt::UnsureLines => "does the drawing show its line?",` |
| 12 | plugin/importer/src/ask.rs:127 | 8 | rule | `Doubt::ByWord(s) => format!("is it a diameter, by \"{}\"?", t(s)),` |
| 12 | plugin/importer/src/points.rs:36 | 7 | function | `fn cut(&self) -> Option<u8> {` |
| 12 | plugin/importer/src/report.rs:97 | 6 | rule | `out.add(` |
| 12 | plugin/importer/src/rows.rs:31 | 6 | rule | `Topic::Hidden => ("hidden", "The PDF has it as a text that may be hidden."),` |
| 12 | plugin/importer/src/doubts.rs:10 | 5 | rule | `out.push([` |
| 12 | plugin/importer/src/points.rs:79 | 4 | rule | `}` |
| 12 | plugin/importer/src/report.rs:265 | 4 | rule | `From::Lines => (` |
| 12 | plugin/importer/src/ask.rs:70 | 3 | rule | `Word::Spaced => "\"equally spaced\": where are the others?",` |
| 12 | plugin/importer/src/ask.rs:144 | 3 | rule | `Doubt::TimesToo(_, n) => format!("is it there {n} times?"),` |
| 12 | plugin/importer/src/measured.rs:78 | 3 | rule | `n => format!(` |
| 12 | plugin/importer/src/points.rs:87 | 3 | rule | `1 => "1 more point: this sheet has too many to list".to_string(),` |
| 12 | plugin/importer/src/rows.rs:57 | 3 | rule | `let all: Vec<&str> = aside.each.iter().map(\|e\| e[0].as_str()).collect();` |
| 12 | plugin/importer/src/rows.rs:82 | 3 | rule | `Topic::Unseen => format!("{text} texts that nobody can see: compare the sizes"),` |
| 12 | plugin/importer/src/without.rs:136 | 3 | rule | `let why = format!("the drawing is in {unit}, and only mm and inches are read.");` |
| road | reader/src/sizes/ground.rs:88 | 16 | function | `fn clipped([a, b]: [Point; 2], area: Area) -> Option<[Point; 2]> {` |
| road | plugin/importer/src/tried.rs:181 | 7 | rule | `}` |
| road | plugin/importer/src/sizes.rs:326 | 6 | rule | `let many = list.all.len() > MAX_ROWS;` |
| road | plugin/importer/src/sizes.rs:355 | 6 | rule | `let its = list.doubts.get(&note).cloned().unwrap_or_default();` |
| road | reader/src/sizes/doubt.rs:255 | 6 | rule | `Self::MaybeLimits(all) => write!(` |
| road | plugin/importer/src/part.rs:193 | 5 | rule | `}` |
| road | plugin/importer/src/lib.rs:298 | 4 | guard | `Err(why) => {` |
| road | reader/src/sizes/doubt.rs:344 | 4 | rule | `Self::Comment(t) => write!(` |
| road | plugin/importer/src/sizes.rs:167 | 3 | rule | `let whole = format!("{read} was taken because it fits its line.");` |
| road | plugin/importer/src/tried.rs:114 | 3 | rule | `", but one line does not fit".into()` |
| road | plugin/src/build/given.rs:186 | 3 | rule | `let said: Vec<String> = said.iter().map(u32::to_string).collect();` |
| road | plugin/src/build/known.rs:61 | 3 | function | `fn default() -> Self {` |
| road | plugin/src/build/plan_told.rs:36 | 3 | function | `pub fn needs(args: &Value) -> BTreeSet<usize> {` |
| road | reader/src/sizes/doubt.rs:245 | 3 | rule | `Self::MoreTolerances(t) => {` |
| road | reader/src/sizes/doubt.rs:283 | 3 | rule | `Self::MaybePitch(all, n) => write!(` |

## What only the real drawings reach

No test holds these rules, but private drawings use them. Pieces of three lines and more.

| slice | file:line | lines | kind | first line |
|---|---|---|---|---|
| 1 | reader/src/upright.rs:171 | 15 | rule | `let corners = [` |
| 1 | reader/src/shapes.rs:202 | 4 | guard | `} else {` |
| 1 | reader/src/unpack.rs:99 | 3 | rule | `let kept = ascii_85(&data);` |
| 3 | reader/src/sizes/phrases.rs:120 | 3 | rule | `&& !words` |
| 4 | reader/src/sizes/limits.rs:115 | 11 | function | `fn mark(&mut self, list: &[usize]) {` |
| 5 | plugin/src/build/dashes.rs:310 | 4 | rule | `_ => row.strokes.iter().for_each(\|n\| {` |
| 5 | plugin/src/build/outer.rs:114 | 3 | function | `fn open_outline(view: &View) -> super::Stop {` |
| 6 | reader/src/sizes/leaders.rs:105 | 8 | rule | `let here = ends.within(around(a.tip, 1.0)).into_iter();` |
| 6 | reader/src/sizes/levels.rs:114 | 4 | function | `pub fn split(ground: &Ground, up: &Run, down: &Run) -> bool {` |
| 11 | plugin/importer/src/meet.rs:146 | 15 | rule | `axis,` |
| 11 | plugin/importer/src/surfaces.rs:220 | 10 | rule | `axis: a,` |
| 11 | plugin/src/build/look_hidden.rs:70 | 3 | guard | `None => [line.0, line.1]` |
| 12 | plugin/importer/src/rows.rs:57 | 3 | rule | `let all: Vec<&str> = aside.each.iter().map(\|e\| e[0].as_str()).collect();` |

## The 30 slowest tests

Seconds, from one run with one test program after the other.

| Seconds | Program | Test |
|---|---|---|
| 37.3 | `pdf2sc_importer` | `sane::marks_off::a_wrong_size_is_found_when_the_marks_are_off_too` |
| 37.2 | `pdf2sc_importer` | `sane::a_wrong_size_is_found` |
| 29.6 | `pdf2sc_importer` | `sane::declared::another_wrong_size_beside_it_is_found` |
| 20.6 | `pdf2sc_importer` | `said_tests::an_open_general_tolerance_is_said_with_its_reason` |
| 20.3 | `open` | `each_drawing_says_why_there_is_no_part` |
| 20.0 | `pdf2sc_importer` | `said_tests::a_text_that_can_be_the_thickness_is_named` |
| 18.2 | `pdf2sc_importer` | `said_tests::many_notes_are_one_row_behind_each_question` |
| 16.5 | `pdf2sc_importer` | `several_tests::each_sheet_gives_what_its_truth_says` |
| 14.9 | `pdf2sc_importer` | `tests::another_part_is_not_kept` |
| 9.7 | `pdf2sc_importer` | `sane::a_right_sheet_is_not_stopped` |
| 9.6 | `own_letters` | `after_some_work_no_shape_is_looked_at_any_more` |
| 9.2 | `pdf2sc_importer` | `unit_tests::a_choice_against_the_drawing_stands_in_the_first_line` |
| 9.1 | `pdf2sc_reader` | `sizes::frame_signs::tests::a_drawn_symbol_is_never_taken_for_another_one` |
| 9.1 | `sizes` | `a_page_that_takes_too_long_is_refused` |
| 8.9 | `pdf2sc_importer` | `work_tests::a_full_sheet_is_looked_through_once` |
| 8.8 | `pdf2sc_importer` | `said_tests::only_what_is_there_is_said` |
| 8.3 | `pdf2sc_importer` | `said_tests::only_what_can_matter_has_a_row` |
| 8.0 | `pdf2sc_importer` | `unit_tests::the_design_names_its_unit` |
| 7.7 | `pdf2sc_importer` | `said_tests::no_row_goes_on_in_the_next_one` |
| 7.5 | `pdf2sc_importer` | `not_to_scale_tests::a_whole_sheet_not_to_scale_says_so_in_the_report` |
| 6.9 | `pdf2sc_importer` | `both_tests::the_report_says_which_unit_was_taken_and_the_largest_difference` |
| 6.8 | `pdf2sc_importer` | `said_tests::a_note_that_is_not_built_is_said` |
| 6.7 | `pdf2sc_importer` | `said_tests::a_text_that_nobody_sees_is_said` |
| 6.7 | `pdf2sc_importer` | `unit_tests::a_choice_against_the_drawing_is_told_without_a_part_too` |
| 6.6 | `pdf2sc_importer` | `choice_tests::a_choice_that_nothing_speaks_for_stands_in_the_first_line` |
| 6.4 | `pdf2sc_importer` | `said_tests::a_dimension_line_without_a_number_is_said` |
| 6.3 | `pdf2sc_importer` | `tests::one_drop_gives_the_part_alone_and_the_sheet_hidden` |
| 6.1 | `pdf2sc_importer` | `said_tests::a_loose_tolerance_is_said` |
| 6.1 | `pdf2sc_importer` | `guessed_unit_tests::what_can_mislead_is_still_asked` |
| 5.9 | `pdf2sc_importer` | `work_tests::what_is_missing_is_looked_for_once` |

## Functions of more than 100 lines

26 in the slices and the road. The share of the time is the mean of made-up and real drawings, natively; changes are commits in the two weeks before.

| lines | function | file | slice | file reached by tests, % | share of the time of the file, % | changes of the file |
|---|---|---|---|---|---|---|
| 240 | `turned` | plugin/src/build/turned.rs:159 | 9 | 93 | 0.0 | 22 |
| 185 | `advice` | plugin/src/build/advice.rs:26 | 10 | 97 | 0.0 | 29 |
| 182 | `read_page` | reader/src/sizes/read.rs:209 | road | 100 | 0.1 | 25 |
| 179 | `made` | plugin/src/build/plan.rs:155 | road | 99 | 0.0 | 67 |
| 177 | `general_of` | reader/src/sizes/general.rs:111 | 4 | 95 | 0.0 | 2 |
| 173 | `flat` | plugin/src/build/flat.rs:137 | 9 | 98 | 0.0 | 16 |
| 161 | `find` | plugin/src/build/side_holes.rs:216 | 10 | 97 | 0.0 | 4 |
| 161 | `meet` | plugin/importer/src/meet.rs:9 | 11 | 87 | 0.0 | 2 |
| 145 | `prism` | plugin/src/build/prism.rs:48 | 9 | 98 | 0.0 | 41 |
| 138 | `sized` | plugin/src/build/round_sizes.rs:27 | 10 | 100 | 0.0 | 18 |
| 131 | `fmt` | reader/src/sizes/doubt.rs:228 | road | 69 | 0.0 | 11 |
| 130 | `beside` | reader/src/sizes/beside.rs:166 | 7 | 93 | 0.0 | 5 |
| 128 | `read_in` | plugin/importer/src/sizes.rs:251 | road | 94 | 0.4 | 27 |
| 126 | `sizes_of` | plugin/src/build/given.rs:235 | road | 98 | 0.1 | 35 |
| 126 | `turned_with_holes` | plugin/src/build/axis_holes.rs:221 | 10 | 100 | 0.0 | 4 |
| 124 | `chamfers` | plugin/src/build/chamfers.rs:64 | 10 | 100 | 0.0 | 9 |
| 122 | `on` | plugin/importer/src/surfaces.rs:77 | 11 | 93 | 0.0 | 2 |
| 113 | `title_of` | reader/src/sizes/title.rs:273 | 3 | 97 | 0.0 | 4 |
| 109 | `candidates` | reader/src/sizes/join.rs:258 | 7 | 98 | 0.0 | 2 |
| 109 | `open` | plugin/importer/src/lib.rs:226 | road | 95 | 0.9 | 45 |
| 109 | `answered` | plugin/importer/src/answers.rs:176 | 10b | 94 | 0.0 | 22 |
| 108 | `thread` | plugin/src/build/threads.rs:132 | 10 | 99 | 0.0 | 6 |
| 106 | `placed` | plugin/src/build/unplaced.rs:204 | 10 | 100 | 0.0 | 18 |
| 103 | `unlike` | plugin/src/build/look.rs:261 | 11 | 100 | 0.0 | 21 |
| 103 | `closed_shapes` | plugin/src/build/closed.rs:88 | 5 | 100 | 0.5 | 5 |
| 102 | `no_part` | plugin/importer/src/report/no_part.rs:17 | 12 | 100 | 0.0 | 1 |

## The faults that no Rust test noticed

58 of the 158 that build. The first 21 are the dangerous ones, sorted by reading the code: they can reach a size, a place, a depth or a mark. What they can do is a judgement, not a run. "Sheets": on how many of the 71 made-up sheets the design or the report changed. "Edge": only `<` against `<=`, which matters at one exact value; most of those are no real fault.

| Slice | Fault | Sheets | What it can do |
|---|---|---|---|
| 9 | plugin/src/build/one_plate.rs:22: `replace * with / in mm` | 0 | an inch size in mm: divided by 25.4 instead of multiplied |
| 10b | plugin/src/build/floors.rs:99: `replace + with - in depth_in` | 0 | the depth of a hole from the section: the floor is looked for on the wrong side |
| 10b | plugin/src/build/walls.rs:99: `replace - with + in both_walls` | 0 | the depth from two walls: a floor line at the wrong place counts |
| 10 | plugin/src/build/bites.rs:196: `replace - with + in Prism<'_>::bite_cut` | 0 | where a cut from the side lies along the part |
| 7 | plugin/src/build/places.rs:360: `replace / with % in Solver<'a>::gap` | 0 | the place of a gap: the middle of the view is wrong |
| 8 | plugin/src/build/which_side.rs:43: `replace + with - in nearest` | 0 | which side of a slanting line is the nearer one |
| 8 | plugin/src/build/sane.rs:94: `replace + with - in seen` | 0 | the check of a size against its line: a diameter of a turned part stands at the wrong place |
| 11 | plugin/src/build/over.rs:42: `replace * with / in runs_along` | 0 | the check of lines left over: the side of an angle |
| 11 | plugin/src/build/lost.rs:139: `replace - with / in meets` | 0 | the check for lines that are lost: whether an end meets another line |
| 11 | plugin/src/build/lost.rs:140: `replace * with + in meets` | 0 | the same check |
| 11 | plugin/src/build/lost.rs:196: `replace - with + in no_shared_width` | 0 | the same check: which line it names |
| 9 | plugin/src/build/net.rs:383: `replace + with - in Net::slack` | 0 | how far rounding can move an outline |
| 7 | reader/src/sizes/assign.rs:62: `replace - with + in assign` | 7 | **drops marks:** a number that does not fit its line is no longer noticed |
| 6 | reader/src/sizes/pairs.rs:277: `replace \|\| with && in Finder<'_>::shared` | 6 | **drops marks:** an arrow that two sizes can share is no longer a doubt |
| 7 | reader/src/sizes/places.rs:71: `replace < with > in at_lines` | 0 | whether a number fits a line is turned round |
| 3 | reader/src/sizes/title.rs:327: `delete ! in title_of` | 0 | a value of the title block that a revision changed counts, and the others do not |
| 7 | reader/src/sizes/beside.rs:68: `replace match guard REFERENCE.is(word) with false in join` | 0 | a size for reference (REF) is a normal one |
| 2 | reader/src/sizes/sign_beside.rs:88: `replace match guard matches!(c, '□' \| '↧' \| '⌵' \| '⌴' \| '±') with true in first` | 0 | any known sign before a number is taken as one of a size |
| 10 | plugin/src/build/far_side.rs:169: `replace + with * in Prism<'_>::stand_alone` | 0 | whether a piece stands alone: looked at in the wrong place |
| 10 | plugin/src/build/mouths.rs:89: `replace && with \|\| in pair` | 0 | two outlines that do not belong together are a pair |
| 4 | reader/src/sizes/limits.rs:151: `replace * with + in Finder<'_>::others` | 0 | which numbers belong to a pair of limits |
| 12 | plugin/importer/src/ask.rs:136: `delete match arm Doubt::MaybeCount(s) in ask` | 0 |  |
| 10 | plugin/src/build/lengths.rs:112: `replace match guard all.iter().any(\|n\| n.starts_with("boss")) with true in at_rounds` | 0 |  |
| 1 | reader/src/packed.rs:38: `delete match arm Some(MaybeRef::Ref(_)) in is_changed` | 0 |  |
| 1 | reader/src/shapes.rs:173: `replace * with / in turn` | 4 |  |
| 1 | reader/src/shapes.rs:173: `replace * with / in turn` | 3 |  |
| 6 | reader/src/sizes/angles.rs:96: `replace < with == in chains` | 0 |  |
| 3 | reader/src/sizes/apart.rs:37: `replace * with / in in_gap` | 0 |  |
| 6 | reader/src/sizes/arrows.rs:167: `replace < with == in round_ends` | 0 |  |
| 6 | reader/src/sizes/bare.rs:16: `replace > with == in is_beside` | 0 |  |
| 6 | reader/src/sizes/bare.rs:53: `replace * with + in Page<'_>::is_empty` | 0 |  |
| 2 | reader/src/sizes/brackets.rs:258: `replace * with / in ring` | 0 |  |
| 2 | reader/src/sizes/brackets.rs:76: `replace < with == in strokes_in` | 0 |  |
| 3 | reader/src/sizes/callouts.rs:143: `replace && with \|\| in Callouts<'_>::word` | 0 |  |
| road | reader/src/sizes/doubt.rs:279: `delete match arm Self::TimesOrBy(n, t) in <impl fmt::Display for Doubt>::fmt` | 0 |  |
| road | reader/src/sizes/ground.rs:97: `replace - with / in clipped` | 0 |  |
| 2 | reader/src/sizes/guard.rs:253: `replace * with / in Beside<'_>::is_unknown` | 0 |  |
| 7 | reader/src/sizes/join.rs:217: `replace - with + in above` | 0 |  |
| 3 | reader/src/sizes/level.rs:169: `replace < with == in Rows<'_>::is_free` | 0 |  |
| 4 | reader/src/sizes/limited.rs:125: `replace * with / in Around<'_>::in_lines` | 0 |  |
| 3 | reader/src/sizes/marks.rs:165: `replace > with < in stacked_scale` | 0 |  |
| 3 | reader/src/sizes/notes.rs:196: `replace > with == in led` | 0 |  |
| 3 | reader/src/sizes/notes.rs:151: `replace && with \|\| in Lists<'_>::follow` | 0 |  |
| 3 | reader/src/sizes/phrases.rs:120: `delete ! in sheet_number` | 0 |  |
| 2 | reader/src/sizes/square.rs:126: `replace * with / in is_free` | 0 |  |
| 6 | reader/src/sizes/stepped.rs:182: `replace < with == in Shaped::closes` | 0 |  |
| 6 | reader/src/sizes/strip.rs:143: `replace - with / in apart` | 0 |  |
| 4 | reader/src/sizes/times.rs:50: `replace == with != in written` | 0 |  |
| 7 | plugin/src/build/places.rs:230: `replace > with >= in Solver<'a>::touch` | 0 | edge |
| 11 | plugin/src/build/sheet.rs:261: `replace > with >= in shown` | 0 | edge |
| 8 | plugin/src/build/true_scale.rs:193: `replace < with <= in beside` | 0 | edge |
| 10b | plugin/src/build/unseen.rs:235: `replace > with >= in cutting_lines` | 0 | edge |
| 1 | reader/src/page.rs:313: `replace > with >= in <impl Device<'a> for Page>::draw_glyph_run` | 0 | edge |
| 1 | reader/src/sight.rs:198: `replace > with >= in Rows::add` | 0 | edge |
| 6 | reader/src/sizes/arrows.rs:88: `replace < with <= in touched` | 0 | edge |
| 7 | reader/src/sizes/join.rs:230: `replace < with <= in part` | 0 | edge |
| 7 | reader/src/sizes/join.rs:330: `replace > with >= in candidates` | 0 | edge |
| 4 | reader/src/sizes/words.rs:348: `replace > with >= in read_run` | 0 | edge |

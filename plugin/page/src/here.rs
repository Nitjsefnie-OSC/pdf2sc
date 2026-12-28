//! What the person can do about it on the page itself. The plugin's advice sends people to the web page; here they are
//! there already, so some of it needs other words. The rules themselves are only in the plugin.
//! Provenance: original code.

use pdf2sc_plugin::build::advice::advice;
use pdf2sc_plugin::build::floors::TOO_DEEP;
use pdf2sc_plugin::build::threads::COUNTS;
use pdf2sc_plugin::build::views::{NO_LINE_UP, SMALL_SHAPE};

/// The rule as the plugin names it, and what to do in the steps of the page.
pub const HERE: &[(&str, &str)] = &[
    (
        "no lines of the drawing in the file",
        "Tick \"Write the lines of the drawing into it\" below.",
    ),
    (
        "the sheet does not name its projection",
        "Say in step 1 where the view from above stands. The other way round it is another part.",
    ),
    (
        TOO_DEEP,
        "Compare both numbers with the drawing: one of them is wrong.",
    ),
    ("a size without a number", "Add the number in step 2."),
    (
        "a size without a place on the drawing",
        "Mark in step 2 where it belongs.",
    ),
    (
        "only one view",
        "How thick is it? Type it above, beside \"Save for SolidCraft\". A turned part needs no thickness.",
    ),
    (
        "a drawing that does not lie straight",
        "The plugin takes a drawing as it is, or turned by whole quarters (step 1). A sheet that is drawn askew needs a straight PDF.",
    ),
    (
        "a circle that is neither THRU nor has a depth",
        "How deep is it? In step 2, write THRU as what stands beside its number, or mark a note about its depth.",
    ),
    (
        COUNTS,
        "How many holes have it? In step 2, correct the note, or how many times it is there.",
    ),
    (
        "a corner without a size",
        "Go back to the list of the page: it asks for what is missing.",
    ),
    (
        "a hole without a place",
        "Go back to the list of the page: it asks for what is missing.",
    ),
    (
        "a size that ends at no edge",
        "The plugin cannot know what it measures. Look in step 2 whether its mark ends at the edges.",
    ),
    (
        "a hole without a size of its own",
        "Which holes have which size? Say in step 2 how many times each size is there.",
    ),
    (
        "a size for another number of holes",
        "Which holes have which size? Say in step 2 how many times each size is there.",
    ),
    (NO_LINE_UP, ONE_PART),
    (SAME_SIDE, ONE_PART),
    (
        SMALL_SHAPE,
        "Is it a view of the part, or a mark of the sheet? A view has to stand in line with another one.",
    ),
];

const SAME_SIDE: &str = "two views on the same side";
const ONE_PART: &str = "Which views belong to the part? The plugin takes one part at a time, without pictures and without details in another scale.";

/// The first released plugin that has the field "Which views" (#102), such as `Some("0.2.0")`; `None` while no release has
/// it. The page is public with each merge and the plugin is not. A test compares this with the plugin's CHANGELOG.md.
pub const WHICH_VIEWS_SINCE: Option<&str> = None;

/// How the views of one part are chosen: in the plugin, not on the page. `since`: see `WHICH_VIEWS_SINCE`.
pub fn which_views(since: Option<&str>) -> String {
    match since {
        None => "You cannot choose the views in the plugin that is released now. The next version has a field for it, and is not released yet.".into(),
        Some(version) => format!("Save the file, and when you open it in SolidCraft, type the numbers of the views of the part into \"Which views\", such as 1, 3. This needs the plugin {version} or newer."),
    }
}

/// A text of the plugin without the way to the page.
pub fn on_the_page(text: &str) -> String {
    text.replace(" on the web page", "")
}

pub fn here(rule: &str) -> String {
    match HERE.iter().find(|(r, _)| *r == rule) {
        Some((_, words)) if [NO_LINE_UP, SAME_SIDE, SMALL_SHAPE].contains(&rule) => {
            format!("{words} {}", which_views(WHICH_VIEWS_SINCE))
        }
        Some((_, words)) => (*words).into(),
        None => on_the_page(advice(rule)),
    }
}

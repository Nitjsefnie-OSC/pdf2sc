//! What the person can do about it on the page itself. The plugin's advice sends people to the web page; here they are
//! there already, so some of it needs other words. The rules themselves are only in the plugin.
//! Provenance: original code.

use pdf2sc_plugin::build::advice::advice;
use pdf2sc_plugin::build::threads::COUNTS;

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
    ("a size without a number", "Add the number in step 2."),
    (
        "a size without a place on the drawing",
        "Mark in step 2 where it belongs.",
    ),
    (
        "only one view",
        "How thick is it? The plugin needs a second view with that size. From one view it builds only turned parts.",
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
];

/// A text of the plugin without the way to the page.
pub fn on_the_page(text: &str) -> String {
    text.replace(" on the web page", "")
}

pub fn here(rule: &str) -> String {
    match HERE.iter().find(|(r, _)| *r == rule) {
        Some((_, words)) => (*words).into(),
        None => on_the_page(advice(rule)),
    }
}

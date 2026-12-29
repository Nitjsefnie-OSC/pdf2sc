//! A claim: when it is sure, what stays when it changes its form, and that the seam types show the doubts of all their claims.
//! Provenance: original code, after the plan in issue #301 of this repository.

use pdf2sc_sheet::{
    Area, Body, Claim, Form, Margin, Projection, Raised, Settled, Slice, Unit, View, Views, open,
};

type Doubt = &'static str;

#[test]
fn sure_is_one_candidate_or_a_clear_margin_and_no_doubt() {
    let only: Claim<f64, Doubt> = Claim::only(12.5);
    assert_eq!((only.margin(), only.is_sure()), (Margin::Only, true));
    let clear: Claim<f64, Doubt> = Claim::among(12.5, vec![125.0], Margin::Clear);
    assert_eq!((clear.margin(), clear.is_sure()), (Margin::Clear, true));
    let narrow: Claim<f64, Doubt> = Claim::among(12.5, vec![125.0], Margin::Narrow);
    assert_eq!((narrow.margin(), narrow.is_sure()), (Margin::Narrow, false));
    assert!(!only.with_doubt(Slice::Ties, "not joined").is_sure());
}

#[test]
fn the_margin_follows_the_others() {
    // Nothing else fits: no margin can be narrow.
    let alone: Claim<u8, Doubt> = Claim::among(1, vec![], Margin::Narrow);
    assert_eq!(alone.margin(), Margin::Only);
    // Something else fits: "only" is not true, and the careful answer is taken.
    let two: Claim<u8, Doubt> = Claim::among(1, vec![7], Margin::Only);
    assert_eq!(two.margin(), Margin::Narrow);
}

#[test]
fn another_form_keeps_the_others_the_margin_and_the_doubts() {
    let inch: Claim<f64, Doubt> =
        Claim::among(1.0, vec![2.0], Margin::Narrow).with_doubt(Slice::Statements, "no sign");
    let mm = inch.clone().map(|v| v * 25.4);
    assert_eq!((*mm.value(), mm.others()), (25.4, &[50.8][..]));
    assert_eq!((mm.margin(), mm.doubts()), (Margin::Narrow, inch.doubts()));
}

#[test]
fn a_claim_made_from_another_has_its_doubts_first() {
    let text: Claim<&str, Doubt> =
        Claim::only("R.06").with_doubt(Slice::Letters, "sign by its shape");
    let size: Claim<f64, Doubt> =
        Claim::only(0.06).with_doubt(Slice::Statements, "no zero before the point");
    let whats: Vec<Doubt> = size.after(text).doubts().iter().map(|d| d.what).collect();
    assert_eq!(whats, ["sign by its shape", "no zero before the point"]);
}

#[test]
fn the_seam_types_show_the_doubts_of_all_their_claims() {
    let at = |by, what| Raised { by, what };
    let view = View {
        area: Area::of([10.0, 20.0, 110.0, 80.0]),
        part: 0,
        in_line: vec![1],
    };
    assert!(view.area.holds([10.0, 80.0]) && !view.area.holds([9.0, 50.0]));
    let views: Views<Doubt> = Views {
        views: vec![
            Claim::only(view.clone()),
            Claim::only(view).with_doubt(Slice::Views, "a picture?"),
        ],
        fit: vec![Projection::First, Projection::Third],
    };
    assert_eq!(open(&views), [&at(Slice::Views, "a picture?")]);

    let settled: Settled<Doubt> = Settled {
        unit: Claim::among(Unit::Inch, vec![Unit::Mm], Margin::Clear)
            .with_doubt(Slice::Settle, "by the sizes alone"),
        projection: Claim::among(Projection::Third, vec![Projection::First], Margin::Narrow),
        scales: vec![
            Claim::only(Some(0.5)),
            Claim::only(None).with_doubt(Slice::Settle, "one size in this view"),
        ],
    };
    let whats: Vec<Doubt> = open(&settled).iter().map(|d| d.what).collect();
    assert_eq!(whats, ["by the sizes alone", "one size in this view"]);
    assert!(!settled.projection.is_sure());

    let body: Body<Doubt> = Body {
        form: Claim::among(Form::Prismatic, vec![Form::Flat], Margin::Clear),
        long: [
            Claim::only(Some(80.0)),
            Claim::only(Some(40.0)).with_doubt(Slice::Outline, "measured"),
            Claim::only(None).with_doubt(Slice::Outline, "no view shows it"),
        ],
    };
    assert_eq!(open(&body).len(), 2);
    assert_eq!(open(&Some(body)).len(), 2);
    assert!(open(&None::<Body<Doubt>>).is_empty());
}

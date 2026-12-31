//! Border-case tests for `zigzag.rs` (#328): checks that replacing `hypot` with axis reject and squares in `close` never
//! turns a border case, including 1-ULP neighborhoods of `SAME`, Pythagorean triples, subnormals, huge values, infinities,
//! and NaN.
//! Provenance: original code.

use super::*;

fn step(mut v: f64, ulps: i32) -> f64 {
    for _ in 0..ulps.unsigned_abs() {
        v = if ulps > 0 { v.next_up() } else { v.next_down() };
    }
    v
}

#[test]
fn close_matches_dist_at_every_border() {
    let check = |p: P, q: P| {
        assert_eq!(
            close(p, q),
            dist(p, q) < SAME,
            "border turned: p={p:?} q={q:?} dist={:.20}",
            dist(p, q)
        );
    };

    // Exact decimal Pythagorean triple (0.09, 0.12) and axis points, swept over a 17x17 ULP grid.
    for (cx, cy) in [
        (0.09_f64, 0.12_f64),
        (0.12, 0.09),
        (0.15, 0.0),
        (0.0, 0.15),
        (-0.09, 0.12),
    ] {
        for ux in -8..=8 {
            for uy in -8..=8 {
                let (dx, dy) = (step(cx, ux), step(cy, uy));
                for &base in &[0.0, 1.0, 100.0, -1e6, 1e12] {
                    let p = [base, -base * 0.5];
                    check(p, [p[0] + dx, p[1] + dy]);
                }
            }
        }
    }

    // 512 angles around radius SAME, probing both ULP steps and the 1e-9 band transition.
    let offsets = [
        -1e-6, -2e-9, -1e-9, -9e-10, -1e-12, 0.0, 1e-12, 9e-10, 1e-9, 2e-9, 1e-6,
    ];
    for i in 0..512 {
        let a = std::f64::consts::TAU * (i as f64) / 512.0;
        let (ca, sa) = (a.cos(), a.sin());
        for &off in &offsets {
            let r = SAME + off;
            let (dx, dy) = (r * ca, r * sa);
            for ulp in -3..=3 {
                check([10.0, 20.0], [10.0 + step(dx, ulp), 20.0 + dy]);
                check([10.0, 20.0], [10.0 + dx, 20.0 + step(dy, ulp)]);
            }
        }
    }

    // Special floating-point values: zeros, subnormals, overflow-inducing finite values, infinities, NaN.
    let special = [
        0.0,
        -0.0,
        f64::MIN_POSITIVE,
        1e-320,
        SAME.next_down(),
        SAME,
        SAME.next_up(),
        -SAME,
        1e154,
        1e308,
        -1e308,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for &a in &special {
        for &b in &special {
            check([a, b], [0.0, 0.0]);
            check([a, 0.0], [b, 0.0]);
            check([0.0, a], [0.0, b]);
            check([a, b], [b, a]);
        }
    }
}

#[test]
fn is_one_matches_hypot_at_border_lines() {
    let old_is_one = |a: &Flat, b: &Flat| {
        let ([p, q], [u, v]) = (ends(a), ends(b));
        (dist(p, u) < SAME && dist(q, v) < SAME) || (dist(p, v) < SAME && dist(q, u) < SAME)
    };
    let base = [100.0, 200.0, 105.0, 207.0];
    for ux in -4..=4 {
        for uy in -4..=4 {
            let dx = step(0.09, ux);
            let dy = step(0.12, uy);
            let fwd = [base[0] + dx, base[1] + dy, base[2] + dx, base[3] + dy];
            let rev = [base[2] + dx, base[3] + dy, base[0] + dx, base[1] + dy];
            assert_eq!(is_one(&base, &fwd), old_is_one(&base, &fwd));
            assert_eq!(is_one(&base, &rev), old_is_one(&base, &rev));
        }
    }
}

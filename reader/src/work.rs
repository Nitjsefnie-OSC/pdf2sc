//! Refuses a page that takes too long to read, before it is read: hayro walks through a page to its end, and a form that
//! is drawn many times is walked through each time. This goes the same way, but it only counts, and stops at a limit.
//! Provenance: original code on the public interface of hayro-syntax (MIT or Apache-2.0).

use crate::unpack::{TooLong, length};
use hayro_interpret::hayro_syntax::content::TypedIter;
use hayro_interpret::hayro_syntax::content::ops::TypedInstruction;
use hayro_interpret::hayro_syntax::object::dict::keys::{
    BBOX, CONTENTS, FORM, G, RESOURCES, SMASK, SUBTYPE, X_STEP, Y_STEP,
};
use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Object, Rect, Stream};
use hayro_interpret::hayro_syntax::page::{Page, Resources};

/// All that is drawn, unpacked, with each form as often as it is drawn.
const MOST_BYTES: usize = 64 << 20;
/// Forms, masks and patterns. Each takes as long as many lines, also when it is empty.
const MOST_CALLS: usize = 10_000;
/// hayro goes no deeper either, so a form that draws itself comes to an end.
const DEEPEST: usize = 50;

struct Left {
    bytes: usize,
    calls: usize,
}

pub fn check(page: &Page<'_>) -> Result<(), TooLong> {
    let mut left = Left {
        bytes: MOST_BYTES,
        calls: MOST_CALLS,
    };
    // Before `typed_operations`, which unpacks them all.
    if let Some(one) = page.raw().get::<Stream<'_>>(CONTENTS) {
        left.take(&one)?;
    } else if let Some(several) = page.raw().get::<Array<'_>>(CONTENTS) {
        for one in several.iter::<Object<'_>>() {
            if let Object::Stream(one) = one {
                left.take(&one)?;
            }
        }
    }
    left.walk(page.typed_operations(), page.resources(), 0)
}

impl Left {
    fn take(&mut self, stream: &Stream<'_>) -> Result<(), TooLong> {
        self.calls = self.calls.checked_sub(1).ok_or(TooLong)?;
        self.bytes -= length(stream, self.bytes)?;
        Ok(())
    }

    fn walk(
        &mut self,
        mut ops: TypedIter<'_>,
        resources: &Resources<'_>,
        deep: usize,
    ) -> Result<(), TooLong> {
        while let Some(op) = ops.next() {
            match op {
                TypedInstruction::XObject(name) => {
                    if let Some(form) = resources.get_x_object(name.0)
                        && form.dict().get::<Name<'_>>(SUBTYPE).as_deref() == Some(FORM)
                    {
                        self.form(&form, resources, deep)?;
                    }
                }
                TypedInstruction::SetGraphicsState(name) => {
                    let mask = resources
                        .get_ext_g_state(name.0)
                        .and_then(|state| state.get::<Dict<'_>>(SMASK))
                        .and_then(|mask| mask.get::<Stream<'_>>(G));
                    if let Some(mask) = mask {
                        self.form(&mask, resources, deep)?;
                    }
                }
                TypedInstruction::StrokeColorNamed(color) => {
                    self.pattern(color.1, resources, deep)?;
                }
                TypedInstruction::NonStrokeColorNamed(color) => {
                    self.pattern(color.1, resources, deep)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn form(
        &mut self,
        form: &Stream<'_>,
        outside: &Resources<'_>,
        deep: usize,
    ) -> Result<(), TooLong> {
        if deep >= DEEPEST {
            return Ok(());
        }
        self.take(form)?;
        let Ok(content) = form.decoded_data() else {
            return Ok(());
        };
        let ops = TypedIter::new(&content);
        match form.dict().get::<Dict<'_>>(RESOURCES) {
            Some(own) => self.walk(ops, &Resources::new(own), deep + 1),
            None => self.walk(ops, outside, deep + 1),
        }
    }

    /// A pattern is painted once for each of its tiles that reaches into one step.
    fn pattern(
        &mut self,
        name: Option<&Name<'_>>,
        resources: &Resources<'_>,
        deep: usize,
    ) -> Result<(), TooLong> {
        let Some(Object::Stream(pattern)) = name.and_then(|n| resources.get_pattern(n)) else {
            return Ok(());
        };
        let before = (self.bytes, self.calls);
        self.form(&pattern, resources, deep)?;
        let dict = pattern.dict();
        let tiles = |long: f64, step: &[u8]| match dict.get::<f64>(step) {
            Some(step) if step != 0.0 => (long / step).abs().ceil().max(1.0),
            _ => 1.0,
        };
        if let Some(cell) = dict.get::<Rect>(BBOX) {
            let more = tiles(cell.width(), X_STEP) * tiles(cell.height(), Y_STEP) - 1.0;
            let more = more as usize; // a number that is too large becomes the largest one
            let again = |before: usize, now: usize| {
                now.checked_sub((before - now).saturating_mul(more))
                    .ok_or(TooLong)
            };
            self.bytes = again(before.0, self.bytes)?;
            self.calls = again(before.1, self.calls)?;
        }
        Ok(())
    }
}

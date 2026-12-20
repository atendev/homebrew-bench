use super::*;
use crate::effect::Cast;
use std::borrow::Cow;

/// How many casts deep the policy follows a cast before it treats the rest as unread.
pub(super) const CAST_DEPTH: usize = 4;

enum Frame<'a> {
    Borrowed(std::slice::Iter<'a, Effect>),
    Owned(std::vec::IntoIter<Effect>),
}

struct Open<'a> {
    effects: Frame<'a>,
    depth: usize,
    root: Option<(&'a Cast, bool)>,
}

/// What a look-through reached.
pub(super) enum Look<'a> {
    /// An effect that is not a cast.
    Effect(Cow<'a, Effect>),
    /// A cast that does not bind, or sits at the depth limit.
    Unbound,
    /// A cast that binds to no effects.
    Empty,
}

pub(super) struct Reached<'a> {
    pub look: Look<'a>,
    /// Casts passed through to get here: 0 for a top-level effect.
    pub depth: usize,
    /// The top-level cast this was reached through, and whether its spell takes concentration.
    pub root: Option<(&'a Cast, bool)>,
}

/// Walks `effects` in order with each cast replaced by its bound effects, as deep as `limit` casts.
pub(super) struct ThroughCasts<'a, 'b> {
    block: &'b StatBlock,
    book: &'b SpellBook<'b>,
    limit: usize,
    stack: Vec<Open<'a>>,
}

pub(super) fn through_casts<'a, 'b>(block: &'b StatBlock, book: &'b SpellBook<'b>, effects: &'a [Effect], limit: usize) -> ThroughCasts<'a, 'b> {
    ThroughCasts { block, book, limit, stack: vec![Open { effects: Frame::Borrowed(effects.iter()), depth: 0, root: None }] }
}

impl<'a> Iterator for ThroughCasts<'a, '_> {
    type Item = Reached<'a>;

    fn next(&mut self) -> Option<Reached<'a>> {
        loop {
            let open = self.stack.last_mut()?;
            let (depth, root) = (open.depth, open.root);
            let next = match &mut open.effects {
                Frame::Borrowed(it) => it.next().map(Cow::Borrowed),
                Frame::Owned(it) => it.next().map(Cow::Owned),
            };
            let Some(effect) = next else {
                self.stack.pop();
                continue;
            };
            let bound = match &*effect {
                Effect::Cast(_) if depth >= self.limit => Some(None),
                Effect::Cast(cast) => Some(engine::bound_cast_effects(self.block, self.book, cast)),
                _ => None,
            };
            let Some(bound) = bound else { return Some(Reached { look: Look::Effect(effect), depth, root }) };
            let look = match bound {
                None => Look::Unbound,
                Some((fx, _)) if fx.is_empty() => Look::Empty,
                Some((fx, conc)) => {
                    let root = match (depth, effect) {
                        (0, Cow::Borrowed(Effect::Cast(cast))) => Some((cast, conc)),
                        _ => root,
                    };
                    self.stack.push(Open { effects: Frame::Owned(fx.into_iter()), depth: depth + 1, root });
                    continue;
                }
            };
            return Some(Reached { look, depth, root });
        }
    }
}

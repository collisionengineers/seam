//! The parameters of a control sequence, kept in fixed storage.

use super::{Limit, MAX_PARAM_BYTES, MAX_PARAMS, MAX_SUBPARAMS};

/// The parameters of one sequence as it was written. Each parameter carries
/// its subparameters: `38:2:1:2:3` is one parameter, `[38, 2, 1, 2, 3]`.
/// A parameter that was left out (`CSI ;5 H`) is `0`, and so is one that was
/// too large for `u16`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params<'a> {
    values: &'a [u16],
    counts: &'a [u8],
}

impl<'a> Params<'a> {
    /// The number of parameters, those left out included.
    #[must_use]
    pub fn len(&self) -> usize {
        self.counts.len()
    }

    /// Whether the sequence had no parameter at all (`CSI H`).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    /// The `index`-th parameter with its subparameters, or `None` if there is
    /// no such parameter.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&'a [u16]> {
        self.iter().nth(index)
    }

    /// The value of the `index`-th parameter: its first subparameter, `0` when
    /// it was left out, or `None` if there is no such parameter.
    #[must_use]
    pub fn value(&self, index: usize) -> Option<u16> {
        self.get(index).and_then(|param| param.first().copied())
    }

    /// The parameters in order, each with its subparameters.
    pub fn iter(&self) -> ParamIter<'a> {
        ParamIter {
            values: self.values,
            counts: self.counts,
        }
    }
}

impl<'a> IntoIterator for Params<'a> {
    type Item = &'a [u16];
    type IntoIter = ParamIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// See [`Params::iter`].
#[derive(Clone, Debug)]
pub struct ParamIter<'a> {
    values: &'a [u16],
    counts: &'a [u8],
}

impl<'a> Iterator for ParamIter<'a> {
    type Item = &'a [u16];

    fn next(&mut self) -> Option<Self::Item> {
        let (count, counts) = self.counts.split_first()?;
        self.counts = counts;
        let (param, values) = self.values.split_at(usize::from(*count));
        self.values = values;
        Some(param)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.counts.len(), Some(self.counts.len()))
    }
}

impl ExactSizeIterator for ParamIter<'_> {}

/// A parameter list under construction. A `;` closes a parameter, a `:` adds
/// a subparameter to the open one, and the digits before either are its value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ParamBuffer {
    values: [u16; MAX_SUBPARAMS],
    /// Subparameters of each closed parameter, then of the open one.
    counts: [u8; MAX_PARAMS],
    value_count: u8,
    /// The open parameter's index: the number of closed parameters.
    group: u8,
    /// The number being collected.
    value: u16,
    /// Whether any parameter byte was seen.
    seen: bool,
    /// Parameter bytes so far, while there is room.
    bytes: u8,
}

impl ParamBuffer {
    pub(super) fn clear(&mut self) {
        self.values = [0; MAX_SUBPARAMS];
        self.counts = [0; MAX_PARAMS];
        self.value_count = 0;
        self.group = 0;
        self.value = 0;
        self.seen = false;
        self.bytes = 0;
    }

    pub(super) fn view(&self) -> Params<'_> {
        let open = usize::from(self.group);
        let groups = open + usize::from(open < MAX_PARAMS && self.counts[open] != 0);
        Params {
            values: &self.values[..usize::from(self.value_count)],
            counts: &self.counts[..groups],
        }
    }

    /// A digit of the open parameter.
    pub(super) fn digit(&mut self, digit: u8) -> Option<Limit> {
        self.value = self
            .value
            .saturating_mul(10)
            .saturating_add(u16::from(digit));
        self.seen = true;
        self.count_byte()
    }

    /// `:`: the value so far becomes a subparameter of the open parameter.
    pub(super) fn colon(&mut self) -> Option<Limit> {
        self.seen = true;
        self.count_byte().or_else(|| self.push())
    }

    /// `;`: the open parameter closes.
    pub(super) fn semicolon(&mut self) -> Option<Limit> {
        self.seen = true;
        let limit = self.count_byte().or_else(|| self.push());
        self.group = self
            .group
            .saturating_add(1)
            .min(u8::try_from(MAX_PARAMS).unwrap_or(u8::MAX));
        limit
    }

    /// The end of the sequence: the value being collected is a parameter.
    pub(super) fn finish(&mut self) -> Option<Limit> {
        if self.seen { self.push() } else { None }
    }

    fn count_byte(&mut self) -> Option<Limit> {
        if usize::from(self.bytes) == MAX_PARAM_BYTES {
            return Some(Limit::ParamBytes);
        }
        self.bytes += 1;
        None
    }

    fn push(&mut self) -> Option<Limit> {
        let group = usize::from(self.group);
        if usize::from(self.value_count) == MAX_SUBPARAMS || group == MAX_PARAMS {
            self.value = 0;
            return Some(Limit::Params);
        }
        self.values[usize::from(self.value_count)] = self.value;
        self.value_count += 1;
        self.counts[group] += 1;
        self.value = 0;
        None
    }
}

//! The parameters of a control sequence, kept in fixed storage.

use super::{Limit, MAX_PARAM_BYTES, MAX_PARAMS, MAX_SUBPARAMS};

/// The parameters of one sequence as it was written. Each parameter carries
/// its subparameters: `38:2:1:2:3` is one parameter, `[38, 2, 1, 2, 3]`.
/// An omitted value (`CSI ;5 H`) is `0`. Each value above `u16::MAX`
/// saturates to `65535`.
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ParamBuffer {
    values: [u16; MAX_SUBPARAMS],
    /// Subparameters of each closed parameter, then of the open one.
    counts: [u8; MAX_PARAMS],
    value_count: u8,
    /// The open parameter's index: the number of closed parameters.
    group: u8,
    /// The number being collected.
    value: u16,
    /// Parameter bytes so far, while there is room.
    bytes: u8,
}

impl Default for ParamBuffer {
    fn default() -> Self {
        Self {
            values: [0; MAX_SUBPARAMS],
            counts: [0; MAX_PARAMS],
            value_count: 0,
            group: 0,
            value: 0,
            bytes: 0,
        }
    }
}

impl ParamBuffer {
    pub(super) fn view(&self) -> Params<'_> {
        let open = usize::from(self.group);
        let groups = open + usize::from(self.counts[open] != 0);
        Params {
            values: &self.values[..usize::from(self.value_count)],
            counts: &self.counts[..groups],
        }
    }

    /// A digit of the open parameter.
    pub(super) fn digit(&mut self, digit: u8) -> Option<Limit> {
        if let Some(limit) = self.count_byte() {
            return Some(limit);
        }
        self.value = self
            .value
            .saturating_mul(10)
            .saturating_add(u16::from(digit));
        None
    }

    /// `:`: the value so far becomes a subparameter of the open parameter.
    pub(super) fn colon(&mut self) -> Option<Limit> {
        if let Some(limit) = self.count_byte() {
            return Some(limit);
        }
        self.push();
        None
    }

    /// `;`: the open parameter closes and another one opens, even if empty.
    pub(super) fn semicolon(&mut self) -> Option<Limit> {
        if let Some(limit) = self.count_byte() {
            return Some(limit);
        }
        if usize::from(self.group) + 1 == MAX_PARAMS {
            return Some(Limit::Params);
        }
        self.push();
        self.group += 1;
        None
    }

    /// The end of the sequence: the value being collected is a parameter.
    pub(super) fn finish(&mut self) {
        if self.bytes != 0 {
            self.push();
        }
    }

    fn count_byte(&mut self) -> Option<Limit> {
        if usize::from(self.bytes) == MAX_PARAM_BYTES {
            return Some(Limit::ParamBytes);
        }
        self.bytes += 1;
        None
    }

    fn push(&mut self) {
        // Every separator contributes one value, and the final one uses the
        // extra slot in MAX_SUBPARAMS. Only ';' opens another parameter.
        let group = usize::from(self.group);
        self.values[usize::from(self.value_count)] = self.value;
        self.value_count += 1;
        self.counts[group] += 1;
        self.value = 0;
    }
}

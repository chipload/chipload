// SPDX-License-Identifier: GPL-3.0-or-later
//! A project tool's number changed, and every operation that names it following (issue #17).

use std::collections::BTreeMap;

use super::Job;

/// The numbers a tool may have: its T word in the G-code; the library's range too.
pub const TOOL_NUMBERS: std::ops::RangeInclusive<i64> = 1..=9999;

/// Why a tool keeps its number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenumberError {
    NoTool(i64),
    Taken(i64),
    OutOfRange(i64),
}

impl std::fmt::Display for RenumberError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoTool(id) => write!(f, "the project has no tool {id}"),
            Self::Taken(id) => write!(f, "tool {id} is taken: another tool has that number"),
            Self::OutOfRange(id) => write!(f, "a tool number is 1 to 9999, got {id}"),
        }
    }
}

impl std::error::Error for RenumberError {}

impl Job {
    /// Tool `from` becomes tool `to`: its own number, and every operation, rest pass, floor,
    /// roughing and smoothing pass that names it, a rest pocket's larger tool too. Refused
    /// when `to` is another tool's or outside [`TOOL_NUMBERS`]; the project is then
    /// unchanged. The same number is no change. Returns how many operations follow.
    pub fn renumber_tool(&mut self, from: i64, to: i64) -> Result<usize, RenumberError> {
        let index = self
            .tools
            .iter()
            .position(|t| t.id == from)
            .ok_or(RenumberError::NoTool(from))?;
        if !TOOL_NUMBERS.contains(&to) {
            return Err(RenumberError::OutOfRange(to));
        }
        if to == from {
            return Ok(0);
        }
        if self.tools.iter().any(|t| t.id == to) {
            return Err(RenumberError::Taken(to));
        }
        let ids = BTreeMap::from([(from, to)]);
        let mut changed = 0;
        for op in &mut self.operations {
            if op.tool_ids().contains(&from) {
                op.remap_tools(&ids);
                changed += 1;
            }
        }
        if let Some(tool) = self.tools.get_mut(index) {
            tool.id = to;
        }
        Ok(changed)
    }
}

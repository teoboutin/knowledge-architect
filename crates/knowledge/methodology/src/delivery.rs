//! Bounded views of one immutable artifact. Always account for the envelope.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Independent limits on rendered UTF-8 bytes and estimated model tokens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeliveryBudget {
    /// Includes headings, part markers and continuation.
    pub bytes: usize,
    /// An estimate, never a promise about a particular tokenizer.
    pub tokens: usize,
}

impl Default for DeliveryBudget {
    fn default() -> Self {
        Self {
            bytes: 14_800,
            tokens: 5_000,
        }
    }
}

impl DeliveryBudget {
    fn fits(self, text: &str) -> bool {
        text.len() <= self.bytes && estimate(text) <= self.tokens
    }
}

fn estimate(text: &str) -> usize {
    let ascii = text.bytes().filter(u8::is_ascii).count();
    text.len() - ascii + ascii.div_ceil(3)
}

/// Exact next unread location in a content-addressed document.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Cursor {
    /// SHA-256 of the entire serialized document.
    pub artifact: String,
    /// One-based semantic unit.
    pub unit: usize,
    /// Zero-based UTF-8 byte offset within that unit.
    pub offset: usize,
}

/// Full deliverable. Use the same serialized bytes for publication and recovery.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Identity of the inputs, including the versions examined.
    pub revision: String,
    /// Brief scope, missing information and required action.
    pub summary: String,
    /// Ordered semantic units, each including source attribution.
    pub units: Vec<String>,
}

/// A page can end a document without including earlier pages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Delivery {
    /// Location requested, also the handle for replay.
    pub start: Cursor,
    /// Exact rendered text.
    pub text: String,
    /// A further page is required when present.
    pub next: Option<Cursor>,
    /// Token estimate for the complete rendered page.
    pub estimated_tokens: usize,
}

impl Delivery {
    /// Detect missing bytes using only the two markers and the received
    /// payload. Equal-length substitutions require the original page.
    pub fn intact(received: &str) -> bool {
        let Some((header, rest)) = received.split_once('\n') else {
            return false;
        };
        let Some(marker) = header.strip_prefix("BEGIN ") else {
            return false;
        };
        let Some((body, footer)) = rest.rsplit_once('\n') else {
            return false;
        };
        if footer.strip_prefix("END ") != Some(marker) {
            return false;
        }
        marker
            .rsplit_once(" payload=")
            .and_then(|(_, n)| n.parse::<usize>().ok())
            == Some(body.len())
    }

    /// Compare a returned page byte for byte, including its middle. This
    /// check needs the received bytes and cannot attest to comprehension.
    pub fn matches(&self, received: &str) -> bool {
        self.text == received
    }
}

impl Document {
    /// Serialize the complete artifact before rendering any page.
    ///
    /// # Errors
    ///
    /// A required field is absent or JSON serialization failed.
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        if self.revision.trim().is_empty()
            || self.summary.trim().is_empty()
            || self.units.is_empty()
            || self.units.iter().any(|u| u.trim().is_empty())
        {
            return Err("empty delivery metadata or unit".into());
        }
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }

    /// Render whole units where possible, splitting a single oversized unit
    /// only when it cannot fit alone. Replay any valid range by its start.
    ///
    /// # Errors
    ///
    /// Invalid document, stale cursor, invalid range or insufficient budget.
    pub fn page(
        &self,
        cursor: Option<&Cursor>,
        budget: DeliveryBudget,
    ) -> Result<Delivery, String> {
        let artifact = digest(&self.bytes()?);
        let start = match cursor {
            Some(c) if c.artifact != artifact => {
                return Err("stale cursor, inspect the original artifact or restart".into())
            }
            Some(c) => c.clone(),
            None => Cursor {
                artifact,
                unit: 1,
                offset: 0,
            },
        };
        let mut index = start.unit.checked_sub(1).ok_or("units start at one")?;
        let mut offset = start.offset;
        if !self
            .units
            .get(index)
            .is_some_and(|s| offset < s.len() && s.is_char_boundary(offset))
        {
            return Err("invalid unit or byte offset".into());
        }
        let mut body = String::new();
        let mut best = None;
        while let Some(unit) = self.units.get(index) {
            let render = |end: usize| {
                let more = end < unit.len();
                let next = if more || index + 1 < self.units.len() {
                    Some(Cursor {
                        artifact: start.artifact.clone(),
                        unit: if more { index + 1 } else { index + 2 },
                        offset: if more { end } else { 0 },
                    })
                } else {
                    None
                };
                let status = match &next {
                    Some(c) => format!("CONTINUE {}@{}", c.unit, c.offset),
                    None if start.unit == 1 && start.offset == 0 => "COMPLETE".into(),
                    None => "FINAL PART".into(),
                };
                let part = format!(
                    "\n[unit {}/{} bytes {}..{} of {}]\n{}\n",
                    index + 1,
                    self.units.len(),
                    offset,
                    end,
                    unit.len(),
                    &unit[offset..end]
                );
                let payload = format!("{}\n{body}{part}", self.summary);
                let marker = format!(
                    "{} {}@{}..{}@{} of {} {status} summary={} payload={}",
                    start.artifact,
                    start.unit,
                    start.offset,
                    index + 1,
                    end,
                    self.units.len(),
                    self.summary.len(),
                    payload.len()
                );
                let text = format!("BEGIN {marker}\n{payload}\nEND {marker}");
                let page = Delivery {
                    start: start.clone(),
                    estimated_tokens: estimate(&text),
                    text,
                    next,
                };
                (part, page)
            };
            // Avoid copying an unbounded unit to discover it cannot fit.
            if unit.len() - offset <= budget.bytes {
                let (part, page) = render(unit.len());
                if budget.fits(&page.text) {
                    body.push_str(&part);
                    best = Some(page);
                    index += 1;
                    offset = 0;
                    continue;
                }
            }
            if best.is_some() {
                break;
            }
            let mut low = offset;
            let mut high = unit
                .len()
                .saturating_sub(1)
                .min(offset.saturating_add(budget.bytes));
            while low < high {
                let mut end = low + (high - low).div_ceil(2);
                while !unit.is_char_boundary(end) {
                    end -= 1;
                }
                if end == low {
                    end += unit[low..].chars().next().ok_or("empty range")?.len_utf8();
                    if end > high {
                        break;
                    }
                }
                let (_, page) = render(end);
                if budget.fits(&page.text) {
                    best = Some(page);
                    low = end;
                } else {
                    high = end - 1;
                }
            }
            if best.is_none() {
                let first = unit[offset..].chars().next().ok_or("empty range")?;
                let (_, minimum) = render(offset + first.len_utf8());
                return Err(format!("retry {} {}@{} with at least {} bytes and {} estimated tokens for one character",start.artifact,start.unit,start.offset,minimum.text.len(),minimum.estimated_tokens));
            }
            break;
        }
        best.ok_or_else(|| "budget cannot carry the envelope and content".into())
    }
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for b in Sha256::digest(bytes) {
        write!(hex, "{b:02x}").expect("writing to a String");
    }
    hex
}

#[cfg(test)]
mod tests;

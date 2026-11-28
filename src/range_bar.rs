//! Where a result sits against the lab's range, as a bar to draw: the range
//! as a band on a track, the value as a mark on it. Only geometry from the
//! lab's own numbers; the value, the range and the flag beside it say the
//! same in words, and the flag, not the bar, says whether it is outside.

use serde::Serialize;

/// Positions along the bar's track, in percent from its start.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RangeBar {
    /// Where the lab's range starts.
    pub band_start: f64,
    /// Where it ends; 100 for a range with no upper end.
    pub band_end: f64,
    /// Where the value sits.
    pub mark: f64,
}

/// The bar for `value` against the lab's range from `low` to `high`, or none
/// when the lab gave no range to draw.
///
/// A range with both ends gets half its width again on each side; "up to"
/// starts the track at zero; "or more" runs the band to the track's end.
/// A value beyond the track widens it, with a little room past the mark.
pub fn range_bar(value: f64, low: Option<f64>, high: Option<f64>) -> Option<RangeBar> {
    if !value.is_finite() {
        return None;
    }
    let (band_low, band_high, mut start, mut end) = match (low, high) {
        (Some(low), Some(high)) if low.is_finite() && high.is_finite() && high > low => {
            let pad = (high - low) / 2.0;
            // Lab values below zero are rare: no track below it for them.
            let start = if low >= 0.0 { (low - pad).max(0.0) } else { low - pad };
            (low, Some(high), start, high + pad)
        }
        (None, Some(high)) if high.is_finite() && high > 0.0 => (0.0, Some(high), 0.0, high * 1.5),
        (Some(low), None) if low.is_finite() && low > 0.0 => (low, None, 0.0, low * 2.0),
        _ => return None,
    };
    let room = (end - start) * 0.08;
    if value < start {
        start = value - room;
    }
    if value > end {
        end = value + room;
    }
    let at = |x: f64| ((x - start) / (end - start) * 1000.0).round() / 10.0;
    Some(RangeBar {
        band_start: at(band_low),
        band_end: band_high.map_or(100.0, at),
        mark: at(value),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(band_start: f64, band_end: f64, mark: f64) -> Option<RangeBar> {
        Some(RangeBar {
            band_start,
            band_end,
            mark,
        })
    }

    #[test]
    fn a_value_inside_a_range_sits_on_its_band() {
        assert_eq!(range_bar(85.0, Some(70.0), Some(100.0)), bar(25.0, 75.0, 50.0));
    }

    #[test]
    fn a_value_far_outside_widens_the_track_to_keep_it_in_view() {
        // The track runs 55 to 115, then widens to 134.8 for the value.
        assert_eq!(range_bar(130.0, Some(70.0), Some(100.0)), bar(18.8, 56.4, 94.0));
        // Below: the track starts at 5.2 instead of 55.
        assert_eq!(range_bar(10.0, Some(70.0), Some(100.0)), bar(59.0, 86.3, 4.4));
    }

    #[test]
    fn the_track_starts_at_zero_rather_than_below_it() {
        assert_eq!(range_bar(1.0, Some(0.5), Some(1.5)), bar(25.0, 75.0, 50.0));
    }

    #[test]
    fn an_up_to_range_starts_at_zero_and_an_or_more_range_runs_to_the_end() {
        assert_eq!(range_bar(150.0, None, Some(200.0)), bar(0.0, 66.7, 50.0));
        assert_eq!(range_bar(55.0, Some(40.0), None), bar(50.0, 100.0, 68.8));
    }

    #[test]
    fn no_range_or_a_broken_one_draws_no_bar() {
        assert_eq!(range_bar(5.0, None, None), None);
        assert_eq!(range_bar(5.0, Some(9.0), Some(3.0)), None);
        assert_eq!(range_bar(f64::NAN, Some(1.0), Some(3.0)), None);
    }
}

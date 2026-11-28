// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The proleptic Gregorian calendar that every backend uses, without depending on any of them.

/// Returns whether `year` has a 29th of February.
const fn is_leap_year(year: i64) -> bool {
	year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Returns the number of days in `month` (1 to 12) of `year`.
///
/// A month outside `1..=12` is never passed: callers derive it from a validated month.
pub(crate) const fn days_in_month(year: i64, month: u8) -> u8 {
	match month {
		2 if is_leap_year(year) => 29,
		2 => 28,
		4 | 6 | 9 | 11 => 30,
		_ => 31,
	}
}

#[cfg(test)]
mod tests {
	use similar_asserts::assert_eq;

	use super::*;

	#[test]
	fn test_leap_years_follow_the_gregorian_rule() {
		assert!(is_leap_year(2024));
		assert!(!is_leap_year(2023));
		assert!(!is_leap_year(1900));
		assert!(is_leap_year(2000));
		assert!(is_leap_year(0));
		assert!(is_leap_year(-4));
		assert!(!is_leap_year(-100));
	}

	#[test]
	fn test_days_in_month() {
		let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
		for (month, length) in (1..=12).zip(lengths) {
			assert_eq!(days_in_month(2023, month), length, "month {month}");
		}
		assert_eq!(days_in_month(2024, 2), 29);
	}

	/// Compares every month of four centuries, and the years around zero, with each backend.
	#[test]
	#[cfg(any(feature = "chrono-04", feature = "time-03", feature = "jiff-1"))]
	fn test_days_in_month_matches_the_backends() {
		for year in (-401..=-399).chain(1600..=2400) {
			for month in 1..=12 {
				let ours = days_in_month(year, month);
				#[cfg(feature = "chrono-04")]
				{
					use chrono::Datelike;
					let first =
						chrono::NaiveDate::from_ymd_opt(i32::try_from(year).unwrap(), month.into(), 1).unwrap();
					let chrono_days = first.num_days_in_month();
					assert_eq!(ours, chrono_days, "chrono {year}-{month}");
				}
				#[cfg(feature = "time-03")]
				{
					let time_month = time::Month::try_from(month).unwrap();
					let time_days = time_month.length(i32::try_from(year).unwrap());
					assert_eq!(ours, time_days, "time {year}-{month}");
				}
				#[cfg(feature = "jiff-1")]
				{
					let first = jiff::civil::Date::new(
						i16::try_from(year).unwrap(),
						i8::try_from(month).unwrap(),
						1,
					)
					.unwrap();
					let jiff_days = first.days_in_month().unsigned_abs();
					assert_eq!(ours, jiff_days, "jiff {year}-{month}");
				}
			}
		}
	}
}

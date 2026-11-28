// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// This file is partially derived from the chrono crate
// Copyright (c) 2014, Kang Seonghoon.
// Licensed under:
// - MIT license (http://opensource.org/licenses/MIT)
// - Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)
// Modifications Copyright (c) 2025 Tim Gorm Kaas-Rasmussen Olsen/RelativeDelta
// Original source: https://github.com/chronotope/chrono/blob/main/src/weekday.rs

use core::fmt;
use core::num::NonZeroI64;

/// The day of week.
///
/// The order of the days of week depends on the context.
/// (This is why this type does *not* implement `PartialOrd` or `Ord` traits.)
/// One should prefer `*_from_monday` or `*_from_sunday` methods to get the correct result.
///
/// # Example
/// ```
/// use relativedelta::Weekday;
///
/// let sunday = Weekday::try_from(6).unwrap();
/// assert_eq!(sunday, Weekday::Sun);
///
/// assert_eq!(sunday.num_days_from_monday(), 6); // starts counting with Monday = 0
/// assert_eq!(sunday.number_from_monday(), 7); // starts counting with Monday = 1
///
/// assert_eq!(sunday.succ(), Weekday::Mon);
/// assert_eq!(sunday.pred(), Weekday::Sat);
/// ```
#[derive(PartialEq, Eq, Copy, Clone, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum Weekday {
	/// Monday.
	#[cfg_attr(feature = "serde", serde(alias = "Monday"))]
	Mon = 0,
	/// Tuesday.
	#[cfg_attr(feature = "serde", serde(alias = "Tuesday"))]
	Tue = 1,
	/// Wednesday.
	#[cfg_attr(feature = "serde", serde(alias = "Wednesday"))]
	Wed = 2,
	/// Thursday.
	#[cfg_attr(feature = "serde", serde(alias = "Thursday"))]
	Thu = 3,
	/// Friday.
	#[cfg_attr(feature = "serde", serde(alias = "Friday"))]
	Fri = 4,
	/// Saturday.
	#[cfg_attr(feature = "serde", serde(alias = "Saturday"))]
	Sat = 5,
	/// Sunday.
	#[cfg_attr(feature = "serde", serde(alias = "Sunday"))]
	Sun = 6,
}

impl Weekday {
	/// Returns the next day in the week.
	///
	/// `w`:        | `Mon` | `Tue` | `Wed` | `Thu` | `Fri` | `Sat` | `Sun`
	/// ----------- | ----- | ----- | ----- | ----- | ----- | ----- | -----
	/// `w.succ()`: | `Tue` | `Wed` | `Thu` | `Fri` | `Sat` | `Sun` | `Mon`
	#[inline]
	#[must_use]
	pub const fn succ(&self) -> Self {
		match *self {
			Self::Mon => Self::Tue,
			Self::Tue => Self::Wed,
			Self::Wed => Self::Thu,
			Self::Thu => Self::Fri,
			Self::Fri => Self::Sat,
			Self::Sat => Self::Sun,
			Self::Sun => Self::Mon,
		}
	}

	/// Returns the previous day in the week.
	///
	/// `w`:        | `Mon` | `Tue` | `Wed` | `Thu` | `Fri` | `Sat` | `Sun`
	/// ----------- | ----- | ----- | ----- | ----- | ----- | ----- | -----
	/// `w.pred()`: | `Sun` | `Mon` | `Tue` | `Wed` | `Thu` | `Fri` | `Sat`
	#[inline]
	#[must_use]
	pub const fn pred(&self) -> Self {
		match *self {
			Self::Mon => Self::Sun,
			Self::Tue => Self::Mon,
			Self::Wed => Self::Tue,
			Self::Thu => Self::Wed,
			Self::Fri => Self::Thu,
			Self::Sat => Self::Fri,
			Self::Sun => Self::Sat,
		}
	}

	/// Returns a day-of-week number starting from Monday = 1. (ISO 8601 weekday number)
	///
	/// `w`:                      | `Mon` | `Tue` | `Wed` | `Thu` | `Fri` | `Sat` | `Sun`
	/// ------------------------- | ----- | ----- | ----- | ----- | ----- | ----- | -----
	/// `w.number_from_monday()`: | 1     | 2     | 3     | 4     | 5     | 6     | 7
	#[inline]
	#[must_use]
	pub const fn number_from_monday(&self) -> u8 {
		self.days_since(Self::Mon) + 1
	}

	/// Returns a day-of-week number starting from Monday = 0.
	///
	/// `w`:                        | `Mon` | `Tue` | `Wed` | `Thu` | `Fri` | `Sat` | `Sun`
	/// --------------------------- | ----- | ----- | ----- | ----- | ----- | ----- | -----
	/// `w.num_days_from_monday()`: | 0     | 1     | 2     | 3     | 4     | 5     | 6
	#[inline]
	#[must_use]
	pub const fn num_days_from_monday(&self) -> u8 {
		self.days_since(Self::Mon)
	}

	/// Returns the number of days since `other`, from 0 to 6.
	///
	/// # Examples
	///
	/// ```
	/// use relativedelta::Weekday::*;
	/// assert_eq!(Mon.days_since(Mon), 0);
	/// assert_eq!(Sun.days_since(Tue), 5);
	/// assert_eq!(Wed.days_since(Sun), 3);
	/// ```
	#[must_use]
	pub const fn days_since(&self, other: Self) -> u8 {
		let lhs = *self as u8;
		let rhs = other as u8;
		if lhs < rhs { 7 + lhs - rhs } else { lhs - rhs }
	}

	/// Returns the `n`th occurrence of this weekday, counted from a date: 2 is the second one on or
	/// after the date, -1 the last one on or before it. The date itself counts as the first
	/// occurrence in either direction, and an `n` of 0 means the same as 1, as dateutil's `MO(0)`
	/// does.
	///
	/// # Examples
	///
	/// ```
	/// use relativedelta::{NthWeekday, Weekday};
	///
	/// let second_tuesday = Weekday::Tue.nth(2);
	/// assert_eq!(second_tuesday.weekday(), Weekday::Tue);
	/// assert_eq!(second_tuesday.n().get(), 2);
	/// assert_eq!(Weekday::Fri.nth(0), NthWeekday::from(Weekday::Fri));
	/// ```
	#[must_use]
	pub const fn nth(self, n: i64) -> NthWeekday {
		let n = match NonZeroI64::new(n) {
			Some(n) => n,
			None => NthWeekday::FIRST,
		};
		NthWeekday {
			weekday: self,
			n,
		}
	}
}

/// The `n`th occurrence of a weekday, counted from a date, like dateutil's `TU(+2)`.
///
/// [`Weekday::nth`] builds one, and a plain [`Weekday`] converts into the first occurrence. Used
/// in a [`RelativeDelta`](crate::RelativeDelta), it moves a date to the `n`th such weekday on or
/// after it, or on or before it for a negative `n`; the date itself counts as the first.
///
/// It serializes as the pair `[weekday, n]`.
///
/// # Examples
///
/// ```
/// use relativedelta::{NthWeekday, Weekday};
///
/// let last_friday = Weekday::Fri.nth(-1);
/// assert_eq!(last_friday.n().get(), -1);
/// assert_eq!(NthWeekday::from(Weekday::Mon), Weekday::Mon.nth(1));
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
	feature = "serde",
	derive(serde::Serialize, serde::Deserialize),
	serde(from = "(Weekday, i64)", into = "(Weekday, i64)")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct NthWeekday {
	weekday: Weekday,
	n: NonZeroI64,
}

impl NthWeekday {
	/// The `n` of a bare weekday, and of an `n` of 0.
	const FIRST: NonZeroI64 = match NonZeroI64::new(1) {
		Some(one) => one,
		None => unreachable!(),
	};

	/// Returns the weekday.
	#[must_use]
	pub const fn weekday(self) -> Weekday {
		self.weekday
	}

	/// Returns which occurrence: positive counts forwards from the date, negative backwards.
	#[must_use]
	pub const fn n(self) -> NonZeroI64 {
		self.n
	}

	/// Returns the signed number of days from a date falling on `current` to this occurrence.
	#[cfg(any(feature = "chrono-04", feature = "time-03", feature = "jiff-1"))]
	pub(crate) fn days_from(self, current: Weekday) -> i64 {
		let n = self.n.get();
		let extra_weeks = (n.saturating_abs() - 1).saturating_mul(7);
		if n > 0 {
			extra_weeks.saturating_add(i64::from(self.weekday.days_since(current)))
		}
		else {
			-extra_weeks.saturating_add(i64::from(current.days_since(self.weekday)))
		}
	}
}

/// The first occurrence, like dateutil's bare `MO`.
impl From<Weekday> for NthWeekday {
	fn from(weekday: Weekday) -> Self {
		weekday.nth(1)
	}
}

/// Lets a plain [`Weekday`] go where an optional [`NthWeekday`] is expected, as in
/// `RelativeDelta::with_weekday(Weekday::Fri)`.
impl From<Weekday> for Option<NthWeekday> {
	fn from(weekday: Weekday) -> Self {
		Some(weekday.into())
	}
}

/// Reads the serialized pair; an `n` of 0 means 1, as [`Weekday::nth`] does.
impl From<(Weekday, i64)> for NthWeekday {
	fn from((weekday, n): (Weekday, i64)) -> Self {
		weekday.nth(n)
	}
}

/// Writes the serialized pair.
impl From<NthWeekday> for (Weekday, i64) {
	fn from(nth: NthWeekday) -> Self {
		(nth.weekday, nth.n.get())
	}
}

impl fmt::Display for Weekday {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.pad(match *self {
			Self::Mon => "Mon",
			Self::Tue => "Tue",
			Self::Wed => "Wed",
			Self::Thu => "Thu",
			Self::Fri => "Fri",
			Self::Sat => "Sat",
			Self::Sun => "Sun",
		})
	}
}

/// The error returned when converting a number outside `0..=6` to a [`Weekday`].
///
/// The number it holds is the rejected input.
///
/// # Examples
///
/// ```
/// use relativedelta::weekday::InvalidWeekday;
/// use relativedelta::Weekday;
///
/// assert_eq!(Weekday::try_from(7), Err(InvalidWeekday(7)));
/// let message = InvalidWeekday(7).to_string();
/// assert_eq!(message, "7 is not a weekday number; expected 0 (Monday) through 6 (Sunday)");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("{0} is not a weekday number; expected 0 (Monday) through 6 (Sunday)")]
pub struct InvalidWeekday(pub u8);

/// Converts the number of days from Monday, as [`Weekday::num_days_from_monday`] returns it.
///
/// # Errors
///
/// Returns [`InvalidWeekday`] for a number outside `0..=6`.
///
/// # Examples
///
/// ```
/// use relativedelta::Weekday;
///
/// assert_eq!(Weekday::try_from(0), Ok(Weekday::Mon));
/// assert_eq!(Weekday::try_from(6), Ok(Weekday::Sun));
/// assert!(Weekday::try_from(7).is_err());
/// ```
impl TryFrom<u8> for Weekday {
	type Error = InvalidWeekday;

	fn try_from(value: u8) -> Result<Self, Self::Error> {
		match value {
			0 => Ok(Self::Mon),
			1 => Ok(Self::Tue),
			2 => Ok(Self::Wed),
			3 => Ok(Self::Thu),
			4 => Ok(Self::Fri),
			5 => Ok(Self::Sat),
			6 => Ok(Self::Sun),
			_ => Err(InvalidWeekday(value)),
		}
	}
}

#[cfg(test)]
mod tests {
	use similar_asserts::assert_eq;

	use super::*;

	#[test]
	#[cfg(any(feature = "chrono-04", feature = "time-03", feature = "jiff-1"))]
	fn test_days_from() {
		use Weekday::{Fri, Mon, Tue, Wed};
		// Forward: the current day counts as the first occurrence.
		assert_eq!(Mon.nth(1).days_from(Mon), 0);
		assert_eq!(Mon.nth(1).days_from(Wed), 5);
		assert_eq!(Mon.nth(2).days_from(Wed), 12);
		assert_eq!(Fri.nth(1).days_from(Mon), 4);
		// An n of 0 behaves as 1, as in dateutil.
		assert_eq!(Mon.nth(0).days_from(Wed), 5);
		assert_eq!(Mon.nth(0).days_from(Mon), 0);
		// Backward.
		assert_eq!(Mon.nth(-1).days_from(Mon), 0);
		assert_eq!(Mon.nth(-1).days_from(Wed), -2);
		assert_eq!(Tue.nth(-1).days_from(Mon), -6);
		assert_eq!(Tue.nth(-2).days_from(Mon), -13);
		// Extreme n saturates instead of overflowing.
		assert_eq!(Mon.nth(i64::MAX).days_from(Mon), i64::MAX);
		assert_eq!(Mon.nth(i64::MIN).days_from(Mon), -i64::MAX);
	}

	#[test]
	fn test_nth_zero_is_first() {
		assert_eq!(Weekday::Sat.nth(0), Weekday::Sat.nth(1));
		assert_eq!(NthWeekday::from(Weekday::Sat), Weekday::Sat.nth(1));
		assert_eq!(
			Option::<NthWeekday>::from(Weekday::Sat),
			Some(Weekday::Sat.nth(1))
		);
	}

	#[test]
	#[cfg(feature = "serde")]
	fn test_nth_weekday_serde_is_a_pair() {
		let json = serde_json::to_string(&Weekday::Tue.nth(-2)).unwrap();
		assert_eq!(json, r#"["Tue",-2]"#);
		let read: NthWeekday = serde_json::from_str(&json).unwrap();
		assert_eq!(read, Weekday::Tue.nth(-2));
		// A stored 0 reads as 1, as dateutil treats MO(0).
		let zero: NthWeekday = serde_json::from_str(r#"["Tue",0]"#).unwrap();
		assert_eq!(zero, Weekday::Tue.nth(1));
	}

	#[test]
	fn test_days_since() {
		for i in 0..7 {
			let base_day = Weekday::try_from(i).unwrap();

			assert_eq!(
				base_day.num_days_from_monday(),
				base_day.days_since(Weekday::Mon)
			);

			assert_eq!(base_day.days_since(base_day), 0);

			assert_eq!(base_day.days_since(base_day.pred()), 1);
			assert_eq!(base_day.days_since(base_day.pred().pred()), 2);
			assert_eq!(base_day.days_since(base_day.pred().pred().pred()), 3);
			assert_eq!(base_day.days_since(base_day.pred().pred().pred().pred()), 4);
			assert_eq!(
				base_day.days_since(base_day.pred().pred().pred().pred().pred()),
				5
			);
			assert_eq!(
				base_day.days_since(base_day.pred().pred().pred().pred().pred().pred()),
				6
			);

			assert_eq!(base_day.days_since(base_day.succ()), 6);
			assert_eq!(base_day.days_since(base_day.succ().succ()), 5);
			assert_eq!(base_day.days_since(base_day.succ().succ().succ()), 4);
			assert_eq!(base_day.days_since(base_day.succ().succ().succ().succ()), 3);
			assert_eq!(
				base_day.days_since(base_day.succ().succ().succ().succ().succ()),
				2
			);
			assert_eq!(
				base_day.days_since(base_day.succ().succ().succ().succ().succ().succ()),
				1
			);
		}
	}

	#[test]
	#[cfg(feature = "serde")]
	fn test_serde_serialize() {
		use std::vec;

		use Weekday::*;
		use serde_json::to_string;

		let cases: vec::Vec<(Weekday, &str)> = vec![
			(Mon, "\"Mon\""),
			(Tue, "\"Tue\""),
			(Wed, "\"Wed\""),
			(Thu, "\"Thu\""),
			(Fri, "\"Fri\""),
			(Sat, "\"Sat\""),
			(Sun, "\"Sun\""),
		];

		for (weekday, expected_str) in cases {
			let string = to_string(&weekday).unwrap();
			assert_eq!(string, expected_str);
		}
	}

	#[test]
	#[cfg(feature = "serde")]
	fn test_serde_deserialize() {
		use std::vec;

		use Weekday::*;
		use serde_json::from_str;

		let cases: vec::Vec<(&str, Weekday)> = vec![
			("\"Mon\"", Mon),
			("\"Monday\"", Mon),
			("\"Tue\"", Tue),
			("\"Tuesday\"", Tue),
			("\"Wed\"", Wed),
			("\"Wednesday\"", Wed),
			("\"Thu\"", Thu),
			("\"Thursday\"", Thu),
			("\"Fri\"", Fri),
			("\"Friday\"", Fri),
			("\"Sat\"", Sat),
			("\"Saturday\"", Sat),
			("\"Sun\"", Sun),
			("\"Sunday\"", Sun),
		];

		for (str, expected_weekday) in cases {
			let weekday = from_str::<Weekday>(str).unwrap();
			assert_eq!(weekday, expected_weekday);
		}

		let errors: vec::Vec<&str> = vec![
			"\"not a weekday\"",
			"\"monDAYs\"",
			"\"mond\"",
			"mon",
			"\"thur\"",
			"\"thurs\"",
		];

		for str in errors {
			from_str::<Weekday>(str).unwrap_err();
		}
	}

	#[test]
	fn test_try_from_rejects_numbers_past_sunday() {
		for value in 7..=u8::MAX {
			assert_eq!(Weekday::try_from(value), Err(InvalidWeekday(value)));
		}
	}

	#[test]
	fn test_number_from_monday() {
		for i in 0..7 {
			let day = Weekday::try_from(i).unwrap();
			assert_eq!(day.number_from_monday(), i + 1);
			assert_eq!(day.num_days_from_monday(), i);
		}
	}

	#[test]
	#[cfg(feature = "schemars")]
	fn test_schemars_schema() {
		use schemars::JsonSchema;
		use schemars::generate::SchemaGenerator;

		let mut generator = SchemaGenerator::default();
		let schema = Weekday::json_schema(&mut generator);

		// Verify schema is generated successfully with enum variants
		// Enums are represented with oneOf containing const values
		let one_of = schema
			.get("oneOf")
			.and_then(|v| v.as_array())
			.expect("Schema should have oneOf variants");

		assert!(
			one_of.len() >= 7,
			"Schema should contain at least 7 weekday variants"
		);

		// Extract the const values from each variant
		let variants: Vec<String> = one_of
			.iter()
			.filter_map(|v| v.get("const").and_then(|c| c.as_str()).map(String::from))
			.collect();

		// Verify all weekday variants are in the schema
		assert!(
			variants.contains(&"Mon".to_string()),
			"Schema should contain Mon variant"
		);
		assert!(
			variants.contains(&"Tue".to_string()),
			"Schema should contain Tue variant"
		);
		assert!(
			variants.contains(&"Wed".to_string()),
			"Schema should contain Wed variant"
		);
		assert!(
			variants.contains(&"Thu".to_string()),
			"Schema should contain Thu variant"
		);
		assert!(
			variants.contains(&"Fri".to_string()),
			"Schema should contain Fri variant"
		);
		assert!(
			variants.contains(&"Sat".to_string()),
			"Schema should contain Sat variant"
		);
		assert!(
			variants.contains(&"Sun".to_string()),
			"Schema should contain Sun variant"
		);
	}

	#[test]
	#[cfg(all(feature = "schemars", feature = "serde"))]
	fn test_schemars_serde_compatibility() {
		use schemars::JsonSchema;
		use schemars::generate::SchemaGenerator;

		// Create instance and verify it can be serialized while schema is defined
		let weekday = Weekday::Mon;

		// Verify schema generation doesn't fail with serde enabled
		let mut generator = SchemaGenerator::default();
		let schema = Weekday::json_schema(&mut generator);
		assert!(
			schema.get("oneOf").is_some(),
			"Schema should generate successfully with serde"
		);

		// Verify serialization works with schema available
		let serialized = serde_json::to_string(&weekday).unwrap();
		let deserialized: Weekday = serde_json::from_str(&serialized).unwrap();
		assert_eq!(
			weekday, deserialized,
			"Serde + Schemars should work together"
		);
	}
}

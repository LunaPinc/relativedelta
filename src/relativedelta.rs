// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! [`RelativeDelta`], its [`Builder`] and the arithmetic between deltas.

use core::ops;

use num_traits::float::FloatCore;

use crate::weekday::NthWeekday;

const MONTHS_PER_YEAR: MonthsType = 12;
const HOURS_PER_DAY: HoursType = 24;
const MINUTES_PER_HOUR: MinutesType = 60;
const SECONDS_PER_MINUTE: SecondsType = 60;
const NANOSECONDS_PER_SECOND: NanosecondsType = 1_000_000_000;

const MONTH_RANGE: ops::RangeInclusive<MonthType> = 1..=12;
const DAY_RANGE: ops::RangeInclusive<DayType> = 1..=31;
const HOUR_RANGE: ops::RangeInclusive<HourType> = 0..=23;
const MINUTE_RANGE: ops::RangeInclusive<MinuteType> = 0..=59;
const SECOND_RANGE: ops::RangeInclusive<SecondType> = 0..=59;
const NANOSECOND_RANGE: ops::RangeInclusive<NanosecondType> = 0..=999_999_999;

pub(crate) type YearType = i64;
pub(crate) type YearsType = i64;
pub(crate) type MonthType = u8;
pub(crate) type MonthsType = i64;
pub(crate) type DayType = u8;
pub(crate) type DaysType = i64;
pub(crate) type HourType = u8;
pub(crate) type HoursType = i64;
pub(crate) type MinuteType = u8;
pub(crate) type MinutesType = i64;
pub(crate) type SecondType = u8;
pub(crate) type SecondsType = i64;
pub(crate) type NanosecondType = u32;
pub(crate) type NanosecondsType = i64;

/// Collects the fields of a [`RelativeDelta`] before [`build`](Builder::build) or
/// [`try_build`](Builder::try_build) validates and normalizes them.
///
/// Start one with a `RelativeDelta::with_*` constructor, [`RelativeDelta::new_builder`] or
/// [`RelativeDelta::builder`]. Each setter replaces any earlier value of its field; nothing is
/// checked until the build.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Builder {
	/// The fields as set, not yet validated or carried into larger units.
	delta: RelativeDelta,
}

/// Why a [`Builder`] could not become a [`RelativeDelta`]; also the error a deserializer reports.
///
/// # Examples
///
/// ```
/// use relativedelta::{BuildError, RelativeDelta};
///
/// let error = RelativeDelta::with_month(13).try_build().unwrap_err();
/// assert_eq!(error, BuildError::Month(13));
/// assert_eq!(error.to_string(), "month 13 is outside 1..=12");
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum BuildError {
	/// The absolute month is outside `1..=12`.
	#[error("month {0} is outside 1..=12")]
	Month(MonthType),
	/// The absolute day is outside `1..=31`.
	#[error("day {0} is outside 1..=31")]
	Day(DayType),
	/// The absolute hour is outside `0..=23`.
	#[error("hour {0} is outside 0..=23")]
	Hour(HourType),
	/// The absolute minute is outside `0..=59`.
	#[error("minute {0} is outside 0..=59")]
	Minute(MinuteType),
	/// The absolute second is outside `0..=59`.
	#[error("second {0} is outside 0..=59")]
	Second(SecondType),
	/// The absolute nanosecond is outside `0..=999_999_999`.
	#[error("nanosecond {0} is outside 0..=999_999_999")]
	Nanosecond(NanosecondType),
	/// The relative field overflowed `i64` while smaller units were carried into it.
	#[error("{0} overflowed while smaller units were carried into it")]
	Overflow(Field),
}

/// A relative field of a [`RelativeDelta`], as [`BuildError::Overflow`] names it.
///
/// It displays as the field's name, as its getter and setters spell it.
///
/// # Examples
///
/// ```
/// use relativedelta::{BuildError, Field, RelativeDelta};
///
/// let error = RelativeDelta::with_days(i64::MAX).and_hours(24).try_build().unwrap_err();
/// assert_eq!(error, BuildError::Overflow(Field::Days));
/// assert_eq!(Field::Days.to_string(), "days");
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Field {
	/// [`RelativeDelta::years`].
	Years,
	/// [`RelativeDelta::months`].
	Months,
	/// [`RelativeDelta::days`].
	Days,
	/// [`RelativeDelta::hours`].
	Hours,
	/// [`RelativeDelta::minutes`].
	Minutes,
	/// [`RelativeDelta::seconds`].
	Seconds,
	/// [`RelativeDelta::nanoseconds`].
	Nanoseconds,
}

impl core::fmt::Display for Field {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		f.write_str(match self {
			Self::Years => "years",
			Self::Months => "months",
			Self::Days => "days",
			Self::Hours => "hours",
			Self::Minutes => "minutes",
			Self::Seconds => "seconds",
			Self::Nanoseconds => "nanoseconds",
		})
	}
}

/// Defines the builder setter `$method` for the field `$key`.
///
/// The `opt` form is for an absolute field: it accepts the value itself or an `Option`, so
/// `and_day(1)` sets the day and `and_day(None)` clears it. The other form sets a relative field.
macro_rules! impl_and {
	($method:ident, $key:ident, opt $ty:ty, $doc_val:expr) => {
		#[doc = concat!("Sets the absolute ", stringify!($key), ", or clears it with `None`, replacing any earlier value.")]
		#[doc = ""]
		#[doc = "# Examples"]
		#[doc = ""]
		#[doc = "```"]
		#[doc = "# use relativedelta::{RelativeDelta, Weekday};"]
		#[doc = concat!("let delta = RelativeDelta::new_builder().", stringify!($method), "(", stringify!($doc_val), ").build();")]
		#[doc = concat!("assert_eq!(delta.", stringify!($key), "(), Some(", stringify!($doc_val), "));")]
		#[doc = concat!("let cleared = delta.builder().", stringify!($method), "(None).build();")]
		#[doc = concat!("assert_eq!(cleared.", stringify!($key), "(), None);")]
		#[doc = "```"]
		#[inline]
		#[must_use]
		pub fn $method(mut self, $key: impl Into<Option<$ty>>) -> Self {
			self.delta.$key = $key.into();
			self
		}
	};
	($method:ident, $key:ident, $ty:ty, $doc_val:expr) => {
		#[doc = concat!("Sets the relative ", stringify!($key), ", replacing any earlier value.")]
		#[doc = ""]
		#[doc = "# Examples"]
		#[doc = ""]
		#[doc = "```"]
		#[doc = "# use relativedelta::RelativeDelta;"]
		#[doc = concat!("let delta = RelativeDelta::new_builder().", stringify!($method), "(", stringify!($doc_val), ").build();")]
		#[doc = concat!("assert_eq!(delta.", stringify!($key), "(), ", stringify!($doc_val), ");")]
		#[doc = "```"]
		#[inline]
		#[must_use]
		pub const fn $method(mut self, $key: $ty) -> Self {
			self.delta.$key = $key;
			self
		}
	};
}

impl Builder {
	impl_and!(and_year, year, opt YearType, 2020);

	impl_and!(and_years, years, YearsType, 39);

	impl_and!(and_month, month, opt MonthType, 3);

	impl_and!(and_months, months, MonthsType, 6);

	impl_and!(and_day, day, opt DayType, 6);

	impl_and!(and_days, days, DaysType, 6);

	impl_and!(and_weekday, weekday, opt NthWeekday, Weekday::Fri.nth(2));

	impl_and!(and_hour, hour, opt HourType, 12);

	impl_and!(and_hours, hours, HoursType, 12);

	impl_and!(and_minute, minute, opt MinuteType, 30);

	impl_and!(and_minutes, minutes, MinutesType, 30);

	impl_and!(and_second, second, opt SecondType, 45);

	impl_and!(and_seconds, seconds, SecondsType, 45);

	impl_and!(and_nanosecond, nanosecond, opt NanosecondType, 123456789);

	impl_and!(and_nanoseconds, nanoseconds, NanosecondsType, 123456789);

	/// Returns the [`RelativeDelta`], with each relative field carried into the next larger unit
	/// where it exceeds its range: 90 minutes become 1 hour and 30 minutes, and 14 months become
	/// 1 year and 2 months. Days are never carried into months, because months differ in length.
	///
	/// # Panics
	///
	/// When [`try_build`](Self::try_build) would return an error: an absolute field outside its
	/// range, such as month 13, or a relative field that overflows `i64` when carried.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// let delta = RelativeDelta::with_months(14).and_minutes(90).build();
	/// assert_eq!((delta.years(), delta.months()), (1, 2));
	/// assert_eq!((delta.hours(), delta.minutes()), (1, 30));
	/// ```
	#[must_use]
	pub fn build(&self) -> RelativeDelta {
		match self.try_build() {
			Ok(delta) => delta,
			Err(error) => panic!("invalid RelativeDelta: {error}"),
		}
	}

	/// Returns the [`RelativeDelta`] like [`build`](Self::build) does, or why it is invalid.
	///
	/// # Errors
	///
	/// [`BuildError`] for an absolute field outside its range, or for a relative field that
	/// overflows `i64` when smaller units are carried into it.
	///
	/// # Examples
	///
	/// ```
	/// use relativedelta::{BuildError, RelativeDelta};
	///
	/// assert!(RelativeDelta::with_day(31).try_build().is_ok());
	/// assert_eq!(RelativeDelta::with_hour(24).try_build(), Err(BuildError::Hour(24)));
	/// ```
	pub fn try_build(&self) -> Result<RelativeDelta, BuildError> {
		let mut delta = self.delta;
		delta.check_absolutes()?;
		delta.carry_relatives().map_err(BuildError::Overflow)?;
		Ok(delta)
	}
}

/// Returns an error built from `value` when it is set and outside `range`.
fn check_range<T: PartialOrd + Copy>(
	value: Option<T>,
	range: &ops::RangeInclusive<T>,
	error: fn(T) -> BuildError,
) -> Result<(), BuildError> {
	match value {
		Some(value) if !range.contains(&value) => Err(error(value)),
		_ => Ok(()),
	}
}

/// Moves whole multiples of `per_larger` from `smaller` into `larger`, keeping the sign of each.
fn carry(
	smaller: &mut i64,
	larger: &mut i64,
	per_larger: i64,
	larger_field: Field,
) -> Result<(), Field> {
	let carried = *smaller / per_larger;
	*smaller %= per_larger;
	*larger = larger.checked_add(carried).ok_or(larger_field)?;
	Ok(())
}

/// A rule for moving dates: relative fields that shift a date by an amount, absolute fields
/// that set part of it, and an optional weekday to move to.
///
/// Applied with `date + delta` or [`checked_add`](Self::checked_add), the absolute fields are set
/// first, then the relative fields are added (months and years first, clamping the day to the
/// month's length), and the weekday jump comes last. This follows Python's
/// `dateutil.relativedelta`.
///
/// Relative fields are normalized when built: 90 minutes are stored as 1 hour and 30 minutes, so
/// equal amounts compare equal.
///
/// # Examples
///
/// ```
/// use relativedelta::RelativeDelta;
///
/// let years1 = RelativeDelta::with_years(1).build();
/// let months12 = RelativeDelta::with_months(12).build();
/// assert_eq!(years1, months12);
///
/// let months47 = RelativeDelta::with_months(47).build();
/// assert_eq!((months47.years(), months47.months()), (3, 11));
///
/// // A later setter for the same field replaces the earlier one.
/// let months6 = RelativeDelta::with_months(12).and_months(6).build();
/// assert_eq!(months6, RelativeDelta::with_months(6).build());
///
/// // Absolute fields take the value itself; `None` clears one again.
/// let delta = RelativeDelta::with_year(2020).and_month(1).and_days(12).build();
/// assert_eq!(delta.month(), Some(1));
/// assert_eq!(delta.builder().and_month(None).build().month(), None);
/// ```
///
/// Operators:
///
/// ```
/// # use relativedelta::RelativeDelta;
/// // Adding and subtracting combine the relative fields. An absolute field set on both sides comes
/// // from the right operand of `+` and the left operand of `-`, as in dateutil.
/// let lhs = RelativeDelta::with_year(2020).and_years(-4).and_months(3).build();
/// let rhs = RelativeDelta::with_year(2021).and_years(1).and_day(1).and_months(42).build();
/// assert_eq!(lhs + rhs, RelativeDelta::with_year(2021).and_day(1).and_years(-3).and_months(45).build());
/// assert_eq!(lhs - rhs, RelativeDelta::with_year(2020).and_day(1).and_years(-5).and_months(-39).build());
/// // Negating and multiplying keep the absolute fields. Multiplying carries a fractional year into
/// // months and a fractional day into hours; a fractional month is dropped.
/// assert_eq!(-lhs, RelativeDelta::with_year(2020).and_years(4).and_months(-3).build());
/// assert_eq!(rhs * 0.5, RelativeDelta::with_year(2021).and_day(1).and_years(2).and_months(3).build());
/// assert_eq!(rhs * 0.5, 0.5 * rhs);
/// assert_eq!(rhs / 2.0, rhs * 0.5);
/// ```
#[cfg_attr(
	all(feature = "chrono-04", feature = "std"),
	doc = r"
With a backend, such as chrono:

```
# use relativedelta::{RelativeDelta, Weekday};
use chrono::{DateTime, TimeZone, Utc};

let start = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
let quarters: Vec<DateTime<Utc>> = (3..=12)
    .step_by(3)
    .map(|month| start + RelativeDelta::with_month(month).and_day(1).build())
    .collect();
assert_eq!(quarters[0], Utc.with_ymd_and_hms(2020, 3, 1, 0, 0, 0).unwrap());
assert_eq!(quarters[3], Utc.with_ymd_and_hms(2020, 12, 1, 0, 0, 0).unwrap());

// The first Monday on or after one year from now.
let first_monday_after_one_year = RelativeDelta::with_years(1).and_weekday(Weekday::Mon).build();
assert_eq!(start + first_monday_after_one_year, Utc.with_ymd_and_hms(2021, 1, 4, 0, 0, 0).unwrap());
```
"
)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
	feature = "serde",
	derive(serde::Serialize, serde::Deserialize),
	serde(into = "serialized::Fields", try_from = "serialized::Fields")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct RelativeDelta {
	years: YearsType,
	months: MonthsType,
	days: DaysType,
	hours: HoursType,
	minutes: MinutesType,
	seconds: SecondsType,
	nanoseconds: NanosecondsType,
	year: Option<YearType>,
	month: Option<MonthType>,
	day: Option<DayType>,
	hour: Option<HourType>,
	minute: Option<MinuteType>,
	second: Option<SecondType>,
	nanosecond: Option<NanosecondType>,
	weekday: Option<NthWeekday>,
}

/// Defines `RelativeDelta::$method`, which starts a builder with the field `$key` set.
///
/// The `opt` form is for an absolute field and accepts the value itself or an `Option`.
macro_rules! impl_with {
	($method:ident, $setter:ident, $key:ident, opt $ty:ty, $doc_val:expr) => {
		#[doc = concat!("Starts a builder with the absolute ", stringify!($key), " set.")]
		#[doc = ""]
		#[doc = "# Examples"]
		#[doc = ""]
		#[doc = "```"]
		#[doc = "# use relativedelta::{RelativeDelta, Weekday};"]
		#[doc = concat!("let delta = RelativeDelta::", stringify!($method), "(", stringify!($doc_val), ").build();")]
		#[doc = concat!("assert_eq!(delta.", stringify!($key), "(), Some(", stringify!($doc_val), "));")]
		#[doc = "```"]
		#[inline]
		#[must_use]
		pub fn $method($key: impl Into<Option<$ty>>) -> Builder {
			Self::new_builder().$setter($key)
		}
	};
	($method:ident, $setter:ident, $key:ident, $ty:ty, $doc_val:expr) => {
		#[doc = concat!("Starts a builder with the relative ", stringify!($key), " set.")]
		#[doc = ""]
		#[doc = "# Examples"]
		#[doc = ""]
		#[doc = "```"]
		#[doc = "# use relativedelta::RelativeDelta;"]
		#[doc = concat!("let delta = RelativeDelta::", stringify!($method), "(", stringify!($doc_val), ").build();")]
		#[doc = concat!("assert_eq!(delta.", stringify!($key), "(), ", stringify!($doc_val), ");")]
		#[doc = "```"]
		#[inline]
		#[must_use]
		pub fn $method($key: $ty) -> Builder {
			Self::new_builder().$setter($key)
		}
	};
}

macro_rules! impl_getter {
	($key:ident, $ty:ty, $doc:literal) => {
		#[doc = $doc]
		#[inline]
		#[must_use]
		pub const fn $key(&self) -> $ty {
			self.$key
		}
	};
}

impl RelativeDelta {
	impl_with!(with_year, and_year, year, opt YearType, 2020);

	impl_with!(with_years, and_years, years, YearsType, 5);

	impl_with!(with_month, and_month, month, opt MonthType, 3);

	impl_with!(with_months, and_months, months, MonthsType, 3);

	impl_with!(with_day, and_day, day, opt DayType, 6);

	impl_with!(with_days, and_days, days, DaysType, 15);

	impl_with!(with_weekday, and_weekday, weekday, opt NthWeekday, Weekday::Fri.nth(-2));

	impl_with!(with_hour, and_hour, hour, opt HourType, 12);

	impl_with!(with_hours, and_hours, hours, HoursType, 12);

	impl_with!(with_minute, and_minute, minute, opt MinuteType, 30);

	impl_with!(with_minutes, and_minutes, minutes, MinutesType, 30);

	impl_with!(with_second, and_second, second, opt SecondType, 45);

	impl_with!(with_seconds, and_seconds, seconds, SecondsType, 45);

	impl_with!(with_nanosecond, and_nanosecond, nanosecond, opt NanosecondType, 123456789);

	impl_with!(
		with_nanoseconds,
		and_nanoseconds,
		nanoseconds,
		NanosecondsType,
		123456789
	);

	impl_getter!(year, Option<YearType>, "Returns the absolute year, if set.");

	impl_getter!(years, YearsType, "Returns the relative years.");

	impl_getter!(
		month,
		Option<MonthType>,
		"Returns the absolute month (1 to 12), if set."
	);

	impl_getter!(
		months,
		MonthsType,
		"Returns the relative months, between -11 and 11."
	);

	impl_getter!(
		day,
		Option<DayType>,
		"Returns the absolute day of the month, if set."
	);

	impl_getter!(days, DaysType, "Returns the relative days.");

	impl_getter!(
		weekday,
		Option<NthWeekday>,
		"Returns the weekday to move to, if set."
	);

	impl_getter!(hour, Option<HourType>, "Returns the absolute hour, if set.");

	impl_getter!(
		hours,
		HoursType,
		"Returns the relative hours, between -23 and 23."
	);

	impl_getter!(
		minute,
		Option<MinuteType>,
		"Returns the absolute minute, if set."
	);

	impl_getter!(
		minutes,
		MinutesType,
		"Returns the relative minutes, between -59 and 59."
	);

	impl_getter!(
		second,
		Option<SecondType>,
		"Returns the absolute second, if set."
	);

	impl_getter!(
		seconds,
		SecondsType,
		"Returns the relative seconds, between -59 and 59."
	);

	impl_getter!(
		nanosecond,
		Option<NanosecondType>,
		"Returns the absolute nanosecond, if set."
	);

	impl_getter!(
		nanoseconds,
		NanosecondsType,
		"Returns the relative nanoseconds, between -999 999 999 and 999 999 999."
	);

	/// Returns a builder with no field set.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// assert!(RelativeDelta::new_builder().build().is_empty());
	/// ```
	#[inline]
	#[must_use]
	pub fn new_builder() -> Builder {
		Builder::default()
	}

	/// Returns a builder holding this delta's fields, to change some of them.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// let delta = RelativeDelta::with_years(1).and_months(2).build();
	/// let changed = delta.builder().and_years(5).build();
	/// assert_eq!((changed.years(), changed.months()), (5, 2));
	/// ```
	#[inline]
	#[must_use]
	pub const fn builder(&self) -> Builder {
		Builder {
			delta: *self,
		}
	}

	/// Returns the relative years and months together, as months.
	///
	/// # Panics
	///
	/// When `years * 12 + months` overflows `i64`; [`checked_total_months`](Self::checked_total_months)
	/// returns `None` instead.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// let delta = RelativeDelta::with_years(2).and_months(6).build();
	/// assert_eq!(delta.total_months(), 30);
	/// ```
	#[must_use]
	pub fn total_months(&self) -> i64 {
		self
			.checked_total_months()
			.unwrap_or_else(|| panic!("total_months overflowed i64 for {} years", self.years))
	}

	/// Returns the relative years and months together, as months, or `None` when that overflows
	/// `i64`.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// assert_eq!(RelativeDelta::with_years(2).and_months(6).build().checked_total_months(), Some(30));
	/// assert_eq!(RelativeDelta::with_years(i64::MAX).build().checked_total_months(), None);
	/// ```
	#[must_use]
	pub const fn checked_total_months(&self) -> Option<i64> {
		match self.years.checked_mul(MONTHS_PER_YEAR) {
			Some(years_as_months) => years_as_months.checked_add(self.months),
			None => None,
		}
	}

	/// Returns whether no field is set, so that applying the delta changes nothing.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// assert!(RelativeDelta::default().is_empty());
	/// assert!(!RelativeDelta::with_years(1).build().is_empty());
	/// ```
	#[inline]
	#[must_use]
	pub fn is_empty(&self) -> bool {
		*self == Self::default()
	}

	/// Returns an error for the first absolute field outside its range.
	fn check_absolutes(&self) -> Result<(), BuildError> {
		check_range(self.month, &MONTH_RANGE, BuildError::Month)?;
		check_range(self.day, &DAY_RANGE, BuildError::Day)?;
		check_range(self.hour, &HOUR_RANGE, BuildError::Hour)?;
		check_range(self.minute, &MINUTE_RANGE, BuildError::Minute)?;
		check_range(self.second, &SECOND_RANGE, BuildError::Second)?;
		check_range(self.nanosecond, &NANOSECOND_RANGE, BuildError::Nanosecond)
	}

	/// Carries each relative field into the next larger unit, from nanoseconds up to days, and
	/// from months to years, or returns the field that overflowed.
	fn carry_relatives(&mut self) -> Result<(), Field> {
		carry(
			&mut self.nanoseconds,
			&mut self.seconds,
			NANOSECONDS_PER_SECOND,
			Field::Seconds,
		)?;
		carry(
			&mut self.seconds,
			&mut self.minutes,
			SECONDS_PER_MINUTE,
			Field::Minutes,
		)?;
		carry(
			&mut self.minutes,
			&mut self.hours,
			MINUTES_PER_HOUR,
			Field::Hours,
		)?;
		carry(&mut self.hours, &mut self.days, HOURS_PER_DAY, Field::Days)?;
		carry(
			&mut self.months,
			&mut self.years,
			MONTHS_PER_YEAR,
			Field::Years,
		)
	}
}

/// The serialized shape of a [`RelativeDelta`], kept apart from the type so that deserializing
/// validates through [`Builder::try_build`]. The shape is a public contract: users store it.
#[cfg(feature = "serde")]
mod serialized {
	use num_traits::Zero;

	use super::{
		BuildError, DayType, DaysType, HourType, HoursType, MinuteType, MinutesType, MonthType,
		MonthsType, NanosecondType, NanosecondsType, NthWeekday, RelativeDelta, SecondType,
		SecondsType, YearType, YearsType,
	};

	/// Every field, with zero and unset fields left out when written and defaulted when read.
	/// Unknown fields, such as `months_f` from 0.3, are ignored.
	#[derive(Default, serde::Serialize, serde::Deserialize)]
	#[cfg_attr(
		feature = "schemars",
		derive(schemars::JsonSchema),
		schemars(rename = "RelativeDelta")
	)]
	#[serde(default)]
	pub(super) struct Fields {
		#[serde(skip_serializing_if = "Zero::is_zero")]
		years: YearsType,
		#[serde(skip_serializing_if = "Zero::is_zero")]
		months: MonthsType,
		#[serde(skip_serializing_if = "Zero::is_zero")]
		days: DaysType,
		#[serde(skip_serializing_if = "Zero::is_zero")]
		hours: HoursType,
		#[serde(skip_serializing_if = "Zero::is_zero")]
		minutes: MinutesType,
		#[serde(skip_serializing_if = "Zero::is_zero")]
		seconds: SecondsType,
		#[serde(skip_serializing_if = "Zero::is_zero")]
		nanoseconds: NanosecondsType,
		#[serde(skip_serializing_if = "Option::is_none")]
		year: Option<YearType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		month: Option<MonthType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		day: Option<DayType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		hour: Option<HourType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		minute: Option<MinuteType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		second: Option<SecondType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		nanosecond: Option<NanosecondType>,
		#[serde(skip_serializing_if = "Option::is_none")]
		weekday: Option<NthWeekday>,
	}

	impl From<RelativeDelta> for Fields {
		fn from(delta: RelativeDelta) -> Self {
			let RelativeDelta {
				years,
				months,
				days,
				hours,
				minutes,
				seconds,
				nanoseconds,
				year,
				month,
				day,
				hour,
				minute,
				second,
				nanosecond,
				weekday,
			} = delta;
			Self {
				years,
				months,
				days,
				hours,
				minutes,
				seconds,
				nanoseconds,
				year,
				month,
				day,
				hour,
				minute,
				second,
				nanosecond,
				weekday,
			}
		}
	}

	impl TryFrom<Fields> for RelativeDelta {
		type Error = BuildError;

		fn try_from(fields: Fields) -> Result<Self, Self::Error> {
			let Fields {
				years,
				months,
				days,
				hours,
				minutes,
				seconds,
				nanoseconds,
				year,
				month,
				day,
				hour,
				minute,
				second,
				nanosecond,
				weekday,
			} = fields;
			Self {
				years,
				months,
				days,
				hours,
				minutes,
				seconds,
				nanoseconds,
				year,
				month,
				day,
				hour,
				minute,
				second,
				nanosecond,
				weekday,
			}
			.builder()
			.try_build()
		}
	}
}

/// Panics because the relative field `field` overflowed `i64` while `doing` something.
#[cold]
#[track_caller]
fn overflowed(field: Field, doing: &str) -> ! {
	panic!("{field} overflowed {doing}")
}

/// Returns `-value`, or `field` when it overflows.
fn negated(value: i64, field: Field) -> Result<i64, Field> {
	value.checked_neg().ok_or(field)
}

/// Returns `value` truncated toward zero, or `field` when it is not a finite number that fits
/// `i64`.
#[allow(
	clippy::cast_possible_truncation,
	reason = "the range check above makes the conversion exact"
)]
fn truncated(value: f64, field: Field) -> Result<i64, Field> {
	// i64::MIN, -2^63, is exact in f64; 2^63 is the first value past i64::MAX.
	const LOWEST: f64 = -9_223_372_036_854_775_808.0;
	let whole = FloatCore::trunc(value);
	if (LOWEST..-LOWEST).contains(&whole) {
		Ok(whole as i64)
	}
	else {
		Err(field)
	}
}

/// Returns `months` truncated toward zero, except that a value within a billionth of a whole
/// number counts as that number, so that 7 years / 12 is 7 months despite float rounding.
fn whole_months(months: f64) -> Result<i64, Field> {
	const TOLERANCE: f64 = 1e-9;
	let nearest = FloatCore::round(months);
	let snapped = if FloatCore::abs(months - nearest) < TOLERANCE {
		nearest
	}
	else {
		months
	};
	truncated(snapped, Field::Months)
}

/// How `+` and `-` combine two deltas, after dateutil's `__add__` and `__sub__`.
#[derive(Clone, Copy)]
enum Combination {
	Sum,
	Difference,
}

impl Combination {
	/// Returns what the combination does, for a panic message.
	const fn doing(self) -> &'static str {
		match self {
			Self::Sum => "adding two RelativeDeltas",
			Self::Difference => "subtracting two RelativeDeltas",
		}
	}

	/// Returns the relative field `field` of the result, or `field` when it overflows.
	fn relative(self, lhs: i64, rhs: i64, field: Field) -> Result<i64, Field> {
		let combined = match self {
			Self::Sum => lhs.checked_add(rhs),
			Self::Difference => lhs.checked_sub(rhs),
		};
		combined.ok_or(field)
	}

	/// Returns an absolute field or the weekday of the result: from the right operand of `+` and
	/// the left operand of `-` where it is set there, and from the other operand otherwise.
	fn absolute<T>(self, lhs: Option<T>, rhs: Option<T>) -> Option<T> {
		match self {
			Self::Sum => rhs.or(lhs),
			Self::Difference => lhs.or(rhs),
		}
	}

	/// Returns `lhs` combined with `rhs`, or the relative field that overflowed.
	fn try_apply(self, lhs: &RelativeDelta, rhs: &RelativeDelta) -> Result<RelativeDelta, Field> {
		let mut delta = RelativeDelta {
			years: self.relative(lhs.years, rhs.years, Field::Years)?,
			months: self.relative(lhs.months, rhs.months, Field::Months)?,
			days: self.relative(lhs.days, rhs.days, Field::Days)?,
			hours: self.relative(lhs.hours, rhs.hours, Field::Hours)?,
			minutes: self.relative(lhs.minutes, rhs.minutes, Field::Minutes)?,
			seconds: self.relative(lhs.seconds, rhs.seconds, Field::Seconds)?,
			nanoseconds: self.relative(lhs.nanoseconds, rhs.nanoseconds, Field::Nanoseconds)?,
			year: self.absolute(lhs.year, rhs.year),
			month: self.absolute(lhs.month, rhs.month),
			day: self.absolute(lhs.day, rhs.day),
			hour: self.absolute(lhs.hour, rhs.hour),
			minute: self.absolute(lhs.minute, rhs.minute),
			second: self.absolute(lhs.second, rhs.second),
			nanosecond: self.absolute(lhs.nanosecond, rhs.nanosecond),
			weekday: self.absolute(lhs.weekday, rhs.weekday),
		};
		delta.carry_relatives()?;
		Ok(delta)
	}

	/// Returns `lhs` combined with `rhs`, or panics naming the relative field that overflowed.
	#[track_caller]
	fn apply(self, lhs: &RelativeDelta, rhs: &RelativeDelta) -> RelativeDelta {
		self
			.try_apply(lhs, rhs)
			.unwrap_or_else(|field| overflowed(field, self.doing()))
	}
}

/// Moves a delta by another delta, so that [`RelativeDelta::checked_add`] adds two deltas.
impl crate::shift::sealed::Shift for RelativeDelta {
	fn checked_shift(&self, delta: &RelativeDelta) -> Option<Self> {
		Combination::Sum.try_apply(delta, self).ok()
	}
}

impl RelativeDelta {
	/// Returns the delta with every relative field negated, or the field that overflowed.
	fn try_neg(&self) -> Result<Self, Field> {
		Ok(Self {
			years: negated(self.years, Field::Years)?,
			months: negated(self.months, Field::Months)?,
			days: negated(self.days, Field::Days)?,
			hours: negated(self.hours, Field::Hours)?,
			minutes: negated(self.minutes, Field::Minutes)?,
			seconds: negated(self.seconds, Field::Seconds)?,
			nanoseconds: negated(self.nanoseconds, Field::Nanoseconds)?,
			..*self
		})
	}

	/// Returns the delta with each relative field multiplied by `factor`, or the field that
	/// overflowed.
	///
	/// The fraction of a year is carried into months, and the fraction of a day into hours,
	/// minutes, seconds and nanoseconds, so `with_years(1) * 0.5` is 6 months. Each carried amount
	/// is truncated toward zero except the nanoseconds, which are rounded to the nearest, so float
	/// rounding cannot turn 7h12m into 7h11m59.999999999s. A fraction of a month is dropped,
	/// because a month has no fixed number of days. dateutil truncates every field instead; see
	/// `DECISIONS.md`. The absolute fields and the weekday are kept.
	#[allow(
		clippy::cast_precision_loss,
		reason = "relative fields beyond 2^53 are far outside any calendar"
	)]
	fn try_mul(&self, factor: f64) -> Result<Self, Field> {
		let years = self.years as f64 * factor;
		let months = self.months as f64 * factor + FloatCore::fract(years) * MONTHS_PER_YEAR as f64;
		let days = self.days as f64 * factor;
		let hours = self.hours as f64 * factor + FloatCore::fract(days) * HOURS_PER_DAY as f64;
		let minutes = self.minutes as f64 * factor + FloatCore::fract(hours) * MINUTES_PER_HOUR as f64;
		let seconds =
			self.seconds as f64 * factor + FloatCore::fract(minutes) * SECONDS_PER_MINUTE as f64;
		let nanoseconds =
			self.nanoseconds as f64 * factor + FloatCore::fract(seconds) * NANOSECONDS_PER_SECOND as f64;
		let mut scaled = Self {
			years: truncated(years, Field::Years)?,
			months: whole_months(months)?,
			days: truncated(days, Field::Days)?,
			hours: truncated(hours, Field::Hours)?,
			minutes: truncated(minutes, Field::Minutes)?,
			seconds: truncated(seconds, Field::Seconds)?,
			nanoseconds: truncated(FloatCore::round(nanoseconds), Field::Nanoseconds)?,
			..*self
		};
		scaled.carry_relatives()?;
		Ok(scaled)
	}

	/// Returns `self - rhs`, or `None` when a relative field overflows `i64`.
	///
	/// The absolute fields and the weekday come from `self` where they are set and from `rhs`
	/// otherwise, as with the `-` operator.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// let week = RelativeDelta::with_days(7).build();
	/// assert_eq!(week.checked_sub(&RelativeDelta::with_days(2).build()), Some(RelativeDelta::with_days(5).build()));
	/// assert_eq!(RelativeDelta::with_days(i64::MIN).build().checked_sub(&RelativeDelta::with_days(1).build()), None);
	/// ```
	#[must_use]
	pub fn checked_sub(&self, rhs: &Self) -> Option<Self> {
		Combination::Difference.try_apply(self, rhs).ok()
	}

	/// Returns `-self`, or `None` when a relative field is `i64::MIN`.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// assert_eq!(RelativeDelta::with_days(2).build().checked_neg(), Some(RelativeDelta::with_days(-2).build()));
	/// assert_eq!(RelativeDelta::with_days(i64::MIN).build().checked_neg(), None);
	/// ```
	#[must_use]
	pub fn checked_neg(&self) -> Option<Self> {
		self.try_neg().ok()
	}

	/// Returns `self * factor`, or `None` when a scaled relative field is NaN, infinite or outside
	/// `i64`.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// assert_eq!(RelativeDelta::with_years(1).build().checked_mul(0.5), Some(RelativeDelta::with_months(6).build()));
	/// assert_eq!(RelativeDelta::with_years(1).build().checked_mul(f64::INFINITY), None);
	/// ```
	#[must_use]
	pub fn checked_mul(&self, factor: f64) -> Option<Self> {
		self.try_mul(factor).ok()
	}

	/// Returns `self / divisor`, or `None` when the divisor is zero or multiplying by its
	/// reciprocal overflows.
	///
	/// # Examples
	///
	/// ```
	/// # use relativedelta::RelativeDelta;
	/// assert_eq!(RelativeDelta::with_days(3).build().checked_div(2.0), Some(RelativeDelta::with_days(1).and_hours(12).build()));
	/// assert_eq!(RelativeDelta::with_days(3).build().checked_div(0.0), None);
	/// ```
	#[must_use]
	pub fn checked_div(&self, divisor: f64) -> Option<Self> {
		if divisor == 0.0 {
			return None;
		}
		self.checked_mul(divisor.recip())
	}
}

/// Returns the negated delta: every relative field negated, the absolute fields and the weekday
/// kept, like dateutil.
///
/// # Panics
///
/// When a relative field is `i64::MIN`; [`RelativeDelta::checked_neg`] returns `None` instead.
impl ops::Neg for RelativeDelta {
	type Output = Self;

	fn neg(self) -> Self {
		self
			.try_neg()
			.unwrap_or_else(|field| overflowed(field, "negating a RelativeDelta"))
	}
}

/// Returns the negated delta, as [`Neg for RelativeDelta`](#impl-Neg-for-RelativeDelta) does.
impl ops::Neg for &RelativeDelta {
	type Output = RelativeDelta;

	fn neg(self) -> RelativeDelta {
		-*self
	}
}

impl_op_ex!(+
	/// Returns the sum of the relative fields, taking each absolute field and the weekday from
	/// `rhs` where it is set and from `self` otherwise, like dateutil.
	///
	/// # Panics
	///
	/// When a relative field of the sum overflows `i64`, or when carrying it into the next unit
	/// does; the message names the field. [`RelativeDelta::checked_add`] returns `None` instead.
	|lhs: &RelativeDelta, rhs: &RelativeDelta| -> RelativeDelta { Combination::Sum.apply(lhs, rhs) }
);

impl_op_ex!(
	-/// Returns the difference of the relative fields, taking each absolute field and the weekday
	/// from `self` where it is set and from `rhs` otherwise, like dateutil.
	///
	/// # Panics
	///
	/// When a relative field of the difference overflows `i64`, or when carrying it into the next
	/// unit does; the message names the field. [`RelativeDelta::checked_sub`] returns `None`
	/// instead.
	|lhs: &RelativeDelta, rhs: &RelativeDelta| -> RelativeDelta {
		Combination::Difference.apply(lhs, rhs)
	}
);

impl_op_ex_commutative!(
	*/// Returns the delta with each relative field multiplied by the factor. The fraction of a year
	/// carries into months and the fraction of a day into hours and smaller units, down to the
	/// nearest nanosecond; the fraction of a month is dropped. The absolute fields and the weekday
	/// are kept.
	///
	/// # Panics
	///
	/// When a scaled relative field is NaN, infinite or outside `i64`; the message names the field.
	/// [`RelativeDelta::checked_mul`] returns `None` instead.
	|lhs: &RelativeDelta, rhs: f64| -> RelativeDelta {
		lhs
			.try_mul(rhs)
			.unwrap_or_else(|field| overflowed(field, "scaling a RelativeDelta"))
	}
);

impl_op_ex!(/
	/// Returns the delta multiplied by the reciprocal of the divisor, as dateutil does.
	///
	/// # Panics
	///
	/// When the divisor is zero, or when multiplying panics. [`RelativeDelta::checked_div`]
	/// returns `None` instead.
	|lhs: &RelativeDelta, rhs: f64| -> RelativeDelta {
		assert!(rhs != 0.0, "divided a RelativeDelta by zero");
		lhs * rhs.recip()
	}
);

#[cfg(test)]
mod tests {
	use similar_asserts::assert_eq;

	use super::*;
	use crate::Weekday;

	/// Returns deltas that both set the year, matching dateutil's
	/// `relativedelta(year=2020, day=1, weekday=MO, years=1)` and
	/// `relativedelta(year=2021, hour=3, months=2)`.
	fn absolutes_on_both_sides() -> (RelativeDelta, RelativeDelta) {
		let lhs = RelativeDelta::with_year(2020)
			.and_day(1)
			.and_weekday(Weekday::Mon)
			.and_years(1)
			.build();
		let rhs = RelativeDelta::with_year(2021)
			.and_hour(3)
			.and_months(2)
			.build();
		(lhs, rhs)
	}

	#[test]
	fn test_add_takes_absolutes_from_the_right_where_set() {
		let (lhs, rhs) = absolutes_on_both_sides();
		let expected = RelativeDelta::with_year(2021)
			.and_day(1)
			.and_hour(3)
			.and_weekday(Weekday::Mon)
			.and_years(1)
			.and_months(2)
			.build();
		assert_eq!(lhs + rhs, expected);
		assert_eq!((rhs + lhs).year(), Some(2020));
	}

	#[test]
	fn test_sub_takes_absolutes_from_the_left_where_set() {
		let (lhs, rhs) = absolutes_on_both_sides();
		let expected = RelativeDelta::with_year(2020)
			.and_day(1)
			.and_hour(3)
			.and_weekday(Weekday::Mon)
			.and_years(1)
			.and_months(-2)
			.build();
		assert_eq!(lhs - rhs, expected);
		assert_eq!((rhs - lhs).year(), Some(2021));
	}

	#[test]
	fn test_negate_and_mul_keep_absolutes_and_weekday() {
		let (lhs, _) = absolutes_on_both_sides();

		let negated = -lhs;
		assert_eq!(negated.years(), -1);
		assert_eq!(negated.year(), Some(2020));
		assert_eq!(negated.day(), Some(1));
		assert_eq!(negated.weekday(), Some(Weekday::Mon.nth(1)));

		let doubled = lhs * 2.0;
		assert_eq!(doubled.years(), 2);
		assert_eq!(doubled.year(), Some(2020));
		assert_eq!(doubled.day(), Some(1));
		assert_eq!(doubled.weekday(), Some(Weekday::Mon.nth(1)));
	}

	#[test]
	fn test_mul_carries_fractional_years_and_days_down() {
		// Half a year is six months, and half a day twelve hours.
		assert_eq!(
			RelativeDelta::with_years(1).build() * 0.5,
			RelativeDelta::with_months(6).build()
		);
		assert_eq!(
			RelativeDelta::with_days(1).build() * 0.5,
			RelativeDelta::with_hours(12).build()
		);
		// A day and a half of minutes carries down to seconds.
		assert_eq!(
			RelativeDelta::with_minutes(3).build() * 0.5,
			RelativeDelta::with_minutes(1).and_seconds(30).build()
		);
		// Truncation is toward zero for negative amounts too.
		assert_eq!(
			RelativeDelta::with_years(-1).build() * 0.5,
			RelativeDelta::with_months(-6).build()
		);
	}

	#[test]
	fn test_mul_and_div_against_dateutil() {
		// relativedelta(years=2, months=4, days=10) * 1.5 == relativedelta(years=3, months=6, days=15)
		assert_eq!(
			RelativeDelta::with_years(2)
				.and_months(4)
				.and_days(10)
				.build()
				* 1.5,
			RelativeDelta::with_years(3)
				.and_months(6)
				.and_days(15)
				.build()
		);
		// relativedelta(days=3, hours=4, minutes=30, seconds=10) / 2
		//     == relativedelta(days=1, hours=2, minutes=15, seconds=5)
		// dateutil drops the half day; this crate carries it into 12 hours (see DECISIONS.md).
		assert_eq!(
			RelativeDelta::with_days(3)
				.and_hours(4)
				.and_minutes(30)
				.and_seconds(10)
				.build()
				/ 2.0,
			RelativeDelta::with_days(1)
				.and_hours(14)
				.and_minutes(15)
				.and_seconds(5)
				.build()
		);
	}

	#[test]
	fn test_mul_drops_a_fractional_month() {
		// 3 months * 0.5 is 1.5 months; the half month cannot become days, so it is dropped.
		assert_eq!(
			RelativeDelta::with_months(3).build() * 0.5,
			RelativeDelta::with_months(1).build()
		);
		// A year and a month halved: 6.5 months, so 6.
		assert_eq!(
			RelativeDelta::with_years(1).and_months(1).build() / 2.0,
			RelativeDelta::with_months(6).build()
		);
	}

	#[test]
	fn test_div_is_mul_by_the_reciprocal() {
		let delta = RelativeDelta::with_years(3).and_days(9).build();
		assert_eq!(delta / 3.0, delta * (1.0 / 3.0));
		assert_eq!(
			delta / 3.0,
			RelativeDelta::with_years(1).and_days(3).build()
		);
	}

	#[test]
	#[should_panic(expected = "divided a RelativeDelta by zero")]
	fn test_div_by_zero_panics() {
		let _ = RelativeDelta::with_years(1).build() / 0.0;
	}

	#[test]
	#[should_panic(expected = "years overflowed scaling a RelativeDelta")]
	fn test_mul_panics_on_overflow() {
		let _ = RelativeDelta::with_years(i64::MAX).build() * 2.0;
	}

	#[test]
	#[should_panic(expected = "years overflowed scaling a RelativeDelta")]
	fn test_mul_panics_on_nan() {
		let _ = RelativeDelta::with_years(1).build() * f64::NAN;
	}

	#[test]
	#[should_panic(expected = "days overflowed adding two RelativeDeltas")]
	fn test_add_panics_on_overflow() {
		let max = RelativeDelta::with_days(i64::MAX).build();
		let _ = max + RelativeDelta::with_days(1).build();
	}

	#[test]
	fn test_checked_ops_match_the_operators() {
		let (lhs, rhs) = absolutes_on_both_sides();
		assert_eq!(lhs.checked_add(&rhs), Some(lhs + rhs));
		assert_eq!(lhs.checked_sub(&rhs), Some(lhs - rhs));
		assert_eq!(lhs.checked_neg(), Some(-lhs));
		assert_eq!(lhs.checked_mul(1.5), Some(lhs * 1.5));
		assert_eq!(lhs.checked_div(4.0), Some(lhs / 4.0));
	}

	#[test]
	fn test_checked_ops_return_none_where_the_operators_panic() {
		let max_days = RelativeDelta::with_days(i64::MAX).build();
		let min_days = RelativeDelta::with_days(i64::MIN).build();
		let one_day = RelativeDelta::with_days(1).build();
		assert_eq!(max_days.checked_add(&one_day), None);
		assert_eq!(min_days.checked_sub(&one_day), None);
		assert_eq!(min_days.checked_neg(), None);
		assert_eq!(max_days.checked_mul(2.0), None);
		assert_eq!(one_day.checked_mul(f64::NAN), None);
		assert_eq!(one_day.checked_div(0.0), None);
		assert_eq!(one_day.checked_div(-0.0), None);
		// 23 hours plus 1 hour carries into days, which overflow.
		let max_days_and_hours = RelativeDelta::with_days(i64::MAX).and_hours(23).build();
		assert_eq!(
			max_days_and_hours.checked_add(&RelativeDelta::with_hours(1).build()),
			None
		);
	}

	#[test]
	fn test_mul_rounds_float_error_away() {
		// 0.3 of a day is 7h12m; truncating each unit in turn gave 7h11m59.999999999s.
		assert_eq!(
			RelativeDelta::with_days(1).build() * 0.3,
			RelativeDelta::with_hours(7).and_minutes(12).build()
		);
		// 7 years / 12 is 7 months, though the months come out as 6.999999999999999 in f64.
		assert_eq!(
			RelativeDelta::with_years(7).build() / 12.0,
			RelativeDelta::with_months(7).build()
		);
		assert_eq!(
			RelativeDelta::with_years(-7).build() / 12.0,
			RelativeDelta::with_months(-7).build()
		);
		// 13 years / 12 is a year and a month; the month left over is 0.9999999999999991.
		assert_eq!(
			RelativeDelta::with_years(13).build() / 12.0,
			RelativeDelta::with_years(1).and_months(1).build()
		);
		// Large amounts scale exactly.
		assert_eq!(
			RelativeDelta::with_hours(1_000_000_000_000).build() * 0.5,
			RelativeDelta::with_hours(500_000_000_000).build()
		);
	}

	#[test]
	fn test_field_displays_as_its_getter() {
		let names = [
			Field::Years,
			Field::Months,
			Field::Days,
			Field::Hours,
			Field::Minutes,
			Field::Seconds,
			Field::Nanoseconds,
		]
		.map(|field| field.to_string());
		assert_eq!(names, [
			"years",
			"months",
			"days",
			"hours",
			"minutes",
			"seconds",
			"nanoseconds"
		]);
	}

	#[test]
	fn test_sub_reaches_a_result_whose_negated_operand_overflows() {
		let lhs = RelativeDelta::with_years(-1).build();
		let rhs = RelativeDelta::with_years(i64::MIN).build();
		assert_eq!(lhs - rhs, RelativeDelta::with_years(i64::MAX).build());
	}

	#[test]
	#[should_panic(expected = "days overflowed subtracting two RelativeDeltas")]
	fn test_sub_panics_on_overflow() {
		let min = RelativeDelta::with_days(i64::MIN).build();
		let _ = min - RelativeDelta::with_days(1).build();
	}

	#[test]
	#[should_panic(expected = "years overflowed negating a RelativeDelta")]
	fn test_negate_panics_on_overflow() {
		let _ = -RelativeDelta::with_years(i64::MIN).build();
	}

	#[test]
	#[should_panic(expected = "total_months overflowed i64")]
	fn test_total_months_panics_on_overflow() {
		let _ = RelativeDelta::with_years(i64::MAX).build().total_months();
	}

	#[test]
	fn test_negate() {
		let rd = RelativeDelta::with_year(2020).and_years(1).build();
		let negated = -rd;
		assert_eq!(negated.year, Some(2020));
		assert_eq!(negated.years, -1);
		assert_eq!(-&rd, negated);
		assert_eq!(-RelativeDelta::default(), RelativeDelta::default());
	}

	#[test]
	fn test_with() {
		let months6 = RelativeDelta::with_months(12).and_months(6).build();
		assert_eq!(months6.months, 6);
		assert_eq!(months6.years, 0);
		assert_eq!(months6.year, None);
	}

	#[test]
	fn test_build_carries_relatives_into_larger_units() {
		let delta = RelativeDelta::with_nanoseconds(1_500_000_000)
			.and_seconds(59)
			.and_minutes(59)
			.and_hours(23)
			.and_months(-13)
			.build();
		let expected = RelativeDelta::with_days(1)
			.and_seconds(0)
			.and_nanoseconds(500_000_000)
			.and_years(-1)
			.and_months(-1)
			.build();
		assert_eq!(delta, expected);
		// Signs are kept per field; days never carry into months.
		let mixed = RelativeDelta::with_hours(-25).and_days(40).build();
		assert_eq!((mixed.days(), mixed.hours()), (39, -1));
		assert_eq!(mixed.months(), 0);
	}

	#[test]
	fn test_try_build_rejects_each_absolute_out_of_range() {
		assert_eq!(
			RelativeDelta::with_month(0).try_build(),
			Err(BuildError::Month(0))
		);
		assert_eq!(
			RelativeDelta::with_month(13).try_build(),
			Err(BuildError::Month(13))
		);
		assert_eq!(
			RelativeDelta::with_day(0).try_build(),
			Err(BuildError::Day(0))
		);
		assert_eq!(
			RelativeDelta::with_day(32).try_build(),
			Err(BuildError::Day(32))
		);
		assert_eq!(
			RelativeDelta::with_hour(24).try_build(),
			Err(BuildError::Hour(24))
		);
		assert_eq!(
			RelativeDelta::with_minute(60).try_build(),
			Err(BuildError::Minute(60))
		);
		assert_eq!(
			RelativeDelta::with_second(60).try_build(),
			Err(BuildError::Second(60))
		);
		assert_eq!(
			RelativeDelta::with_nanosecond(1_000_000_000).try_build(),
			Err(BuildError::Nanosecond(1_000_000_000))
		);
		let edges = RelativeDelta::with_month(12)
			.and_day(31)
			.and_hour(23)
			.and_minute(59)
			.and_second(59)
			.and_nanosecond(999_999_999)
			.try_build();
		assert!(edges.is_ok());
	}

	#[test]
	fn test_try_build_reports_carry_overflow() {
		let overflowing = RelativeDelta::with_days(i64::MAX).and_hours(24).try_build();
		assert_eq!(overflowing, Err(BuildError::Overflow(Field::Days)));
	}

	#[test]
	#[should_panic(expected = "invalid RelativeDelta: month 13 is outside 1..=12")]
	fn test_build_panics_with_the_error() {
		let _ = RelativeDelta::with_month(13).build();
	}

	#[test]
	fn test_absolute_setters_take_a_value_or_an_option() {
		let from_value = RelativeDelta::with_day(1)
			.and_weekday(Weekday::Fri.nth(2))
			.build();
		let from_option = RelativeDelta::with_day(Some(1))
			.and_weekday(Some(Weekday::Fri.nth(2)))
			.build();
		assert_eq!(from_value, from_option);
		let cleared = from_value.builder().and_day(None).and_weekday(None).build();
		assert_eq!(cleared, RelativeDelta::default());
		assert_eq!(
			RelativeDelta::with_weekday(Weekday::Sun).build().weekday(),
			Some(Weekday::Sun.nth(1))
		);
	}

	#[test]
	fn test_builder() {
		let rd = RelativeDelta::new_builder()
			.and_year(2020)
			.and_years(1)
			.and_month(1)
			.and_months(3)
			.and_day(None)
			.and_days(12)
			.and_hour(12)
			.and_hours(1)
			.and_minute(30)
			.and_minutes(15)
			.and_second(45)
			.and_seconds(20)
			.build();
		assert_eq!(rd.years, 1);
		assert_eq!(rd.months, 3);
		assert_eq!(rd.days, 12);
		assert_eq!(rd.hours, 1);
		assert_eq!(rd.minutes, 15);
		assert_eq!(rd.seconds, 20);
		assert_eq!(rd.year, Some(2020));
		assert_eq!(rd.month, Some(1));
		assert_eq!(rd.day, None);
		assert_eq!(rd.hour, Some(12));
		assert_eq!(rd.minute, Some(30));
		assert_eq!(rd.second, Some(45));
		assert_eq!(rd.nanoseconds, 0);

		let rd_rebuilt = rd.builder().build();
		assert_eq!(rd_rebuilt, rd);
	}

	#[test]
	#[cfg(feature = "serde")]
	fn test_deserialize() -> anyhow::Result<()> {
		use serde_json::json;

		let rd = RelativeDelta::with_years(1)
			.and_months(2)
			.and_days(3)
			.build();
		let serialized = serde_json::to_string(&rd)?;
		let deserialized: RelativeDelta = serde_json::from_str(&serialized)?;
		assert_eq!(rd, deserialized);

		let json_data = json!({
			"years": 1,
			"months": 2,
			"days": 3
		});
		let deserialized_from_json: RelativeDelta = serde_json::from_value(json_data)?;
		assert_eq!(rd, deserialized_from_json);

		let json_data = json!({
			"years": 1,
			"months": 15,
			"days": 3,
			"hours": 5,
			"minutes": -65,
		});
		let deserialized_from_json: RelativeDelta = serde_json::from_value(json_data)?;
		assert_eq!(deserialized_from_json.years, 2);
		assert_eq!(deserialized_from_json.months, 3);
		assert_eq!(deserialized_from_json.days, 3);
		assert_eq!(deserialized_from_json.hours, 4);
		assert_eq!(deserialized_from_json.minutes, -5);

		let json_data = json!({
			"years": 1,
			"days": -1,
			"day": 1,
			"weekday": ["Fri", -2],
		});
		let deserialized_from_json: RelativeDelta = serde_json::from_value(json_data.clone())?;
		assert_eq!(deserialized_from_json.years, 1);
		assert_eq!(deserialized_from_json.months, 0);
		assert_eq!(deserialized_from_json.days, -1);
		assert_eq!(deserialized_from_json.weekday, Some(Weekday::Fri.nth(-2)));

		let json = serde_json::to_value(deserialized_from_json)?;
		assert_eq!(json, json_data);

		Ok(())
	}

	#[test]
	#[cfg(feature = "serde")]
	fn test_deserialize_reports_invalid_fields_as_errors() {
		let error = serde_json::from_str::<RelativeDelta>(r#"{"month":13}"#).unwrap_err();
		assert!(
			error.to_string().contains("month 13 is outside 1..=12"),
			"{error}"
		);
		let error = serde_json::from_str::<RelativeDelta>(r#"{"days":9223372036854775807,"hours":24}"#)
			.unwrap_err();
		assert!(error.to_string().contains("days overflowed"), "{error}");
	}

	#[test]
	#[cfg(feature = "serde")]
	fn test_deserialize_reads_0_3_data() -> anyhow::Result<()> {
		// 0.3 wrote `months_f`; 0.4 ignores it. A stored weekday n of 0 reads as 1.
		let old: RelativeDelta =
			serde_json::from_str(r#"{"years":1,"months_f":0.0,"weekday":["Mon",0]}"#)?;
		assert_eq!(
			old,
			RelativeDelta::with_years(1)
				.and_weekday(Weekday::Mon)
				.build()
		);
		Ok(())
	}

	#[test]
	#[cfg(feature = "schemars")]
	fn test_schemars_schema() {
		use schemars::JsonSchema;
		use schemars::generate::SchemaGenerator;

		let mut generator = SchemaGenerator::default();
		let schema = RelativeDelta::json_schema(&mut generator);

		// Verify schema is generated and contains expected properties
		let properties = schema
			.get("properties")
			.and_then(|p| p.as_object())
			.expect("Schema should have object properties");

		// Check for key relative fields
		assert!(
			properties.contains_key("years"),
			"Schema should contain 'years' field"
		);
		assert!(
			properties.contains_key("months"),
			"Schema should contain 'months' field"
		);
		assert!(
			properties.contains_key("days"),
			"Schema should contain 'days' field"
		);
		assert!(
			properties.contains_key("hours"),
			"Schema should contain 'hours' field"
		);
		assert!(
			properties.contains_key("minutes"),
			"Schema should contain 'minutes' field"
		);
		assert!(
			properties.contains_key("seconds"),
			"Schema should contain 'seconds' field"
		);
		assert!(
			properties.contains_key("nanoseconds"),
			"Schema should contain 'nanoseconds' field"
		);

		// Check for key absolute fields
		assert!(
			properties.contains_key("year"),
			"Schema should contain 'year' field"
		);
		assert!(
			properties.contains_key("month"),
			"Schema should contain 'month' field"
		);
		assert!(
			properties.contains_key("day"),
			"Schema should contain 'day' field"
		);
		assert!(
			properties.contains_key("hour"),
			"Schema should contain 'hour' field"
		);
		assert!(
			properties.contains_key("minute"),
			"Schema should contain 'minute' field"
		);
		assert!(
			properties.contains_key("second"),
			"Schema should contain 'second' field"
		);
		assert!(
			properties.contains_key("nanosecond"),
			"Schema should contain 'nanosecond' field"
		);
		assert!(
			properties.contains_key("weekday"),
			"Schema should contain 'weekday' field"
		);
	}

	/// The schema describes what serde writes, not the struct's layout: every written key is a
	/// property, nothing is required because zero and unset fields are left out, and the weekday is
	/// a `[weekday, n]` pair. This breaks if the `schemars` feature stops turning on `serde`.
	#[test]
	#[cfg(feature = "schemars")]
	fn test_schemars_schema_matches_serialized_shape() -> anyhow::Result<()> {
		use std::collections::BTreeSet;

		use anyhow::Context;

		let schema = serde_json::to_value(schemars::schema_for!(RelativeDelta))?;
		let every_field = RelativeDelta::with_years(1)
			.and_months(2)
			.and_days(3)
			.and_hours(4)
			.and_minutes(5)
			.and_seconds(6)
			.and_nanoseconds(7)
			.and_year(2020)
			.and_month(1)
			.and_day(2)
			.and_hour(3)
			.and_minute(4)
			.and_second(5)
			.and_nanosecond(6)
			.and_weekday(Weekday::Tue.nth(2))
			.build();
		let written = serde_json::to_value(every_field)?;

		let properties = schema["properties"]
			.as_object()
			.context("the schema has no properties")?;
		let written_keys = written
			.as_object()
			.context("a RelativeDelta is not written as an object")?
			.keys()
			.collect::<BTreeSet<_>>();
		assert_eq!(written_keys, properties.keys().collect::<BTreeSet<_>>());
		assert_eq!(schema.get("required"), None);
		assert_eq!(written["weekday"], serde_json::json!(["Tue", 2]));
		assert_eq!(schema["$defs"]["NthWeekday"]["type"], "array");
		Ok(())
	}
}

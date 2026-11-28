// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use core::ops;

use chrono::{Datelike, Timelike};
use num_integer::Integer;

use crate::calendar::days_in_month;
use crate::relativedelta::{MonthType, MonthsType};
use crate::shift::sealed::Shift;
use crate::{RelativeDelta, Weekday};

macro_rules! impl_add_sub {
	($base:ty, $ret:ty) => {
		impl ops::Add<$base> for &$crate::RelativeDelta {
			type Output = $ret;

			fn add(self, rhs: $base) -> Self::Output {
				self + &rhs
			}
		}

		impl ops::Add<&$base> for $crate::RelativeDelta {
			type Output = $ret;

			fn add(self, rhs: &$base) -> Self::Output {
				&self + rhs
			}
		}

		impl ops::Add<$base> for $crate::RelativeDelta {
			type Output = $ret;

			fn add(self, rhs: $base) -> Self::Output {
				&self + &rhs
			}
		}

		impl ops::Add<&$crate::RelativeDelta> for &$base {
			type Output = $ret;

			fn add(self, rhs: &$crate::RelativeDelta) -> Self::Output {
				rhs + self
			}
		}

		impl ops::Add<$crate::RelativeDelta> for &$base {
			type Output = $ret;

			fn add(self, rhs: $crate::RelativeDelta) -> Self::Output {
				&rhs + self
			}
		}

		impl ops::Add<&$crate::RelativeDelta> for $base {
			type Output = $ret;

			fn add(self, rhs: &$crate::RelativeDelta) -> Self::Output {
				rhs + &self
			}
		}

		impl ops::Add<$crate::RelativeDelta> for $base {
			type Output = $ret;

			fn add(self, rhs: $crate::RelativeDelta) -> Self::Output {
				rhs + &self
			}
		}

		impl ops::Sub<&$crate::RelativeDelta> for &$base {
			type Output = $ret;

			fn sub(self, rhs: &$crate::RelativeDelta) -> Self::Output {
				self + &(-rhs)
			}
		}

		impl ops::Sub<$crate::RelativeDelta> for &$base {
			type Output = $ret;

			fn sub(self, rhs: $crate::RelativeDelta) -> Self::Output {
				self - &rhs
			}
		}

		impl ops::Sub<&$crate::RelativeDelta> for $base {
			type Output = $ret;

			fn sub(self, rhs: &$crate::RelativeDelta) -> Self::Output {
				&self - rhs
			}
		}

		impl ops::Sub<$crate::RelativeDelta> for $base {
			type Output = $ret;

			fn sub(self, rhs: $crate::RelativeDelta) -> Self::Output {
				&self - &rhs
			}
		}
	};
}

/// The year, month and day a delta resolves a source date to, before the exact duration.
struct DateComponents {
	year: i32,
	month: u32,
	day: u32,
}

struct TimeComponents {
	hour: u32,
	minute: u32,
	second: u32,
	nanosecond: u32,
}

trait CheckedAddDuration: Sized {
	fn checked_add_duration(self, duration: chrono::Duration) -> Option<Self>;
}

impl CheckedAddDuration for chrono::NaiveDate {
	fn checked_add_duration(self, duration: chrono::Duration) -> Option<Self> {
		self.checked_add_signed(duration)
	}
}

impl CheckedAddDuration for chrono::NaiveDateTime {
	fn checked_add_duration(self, duration: chrono::Duration) -> Option<Self> {
		self.checked_add_signed(duration)
	}
}

impl<Tz: chrono::TimeZone> CheckedAddDuration for chrono::DateTime<Tz> {
	fn checked_add_duration(self, duration: chrono::Duration) -> Option<Self> {
		self.checked_add_signed(duration)
	}
}

impl RelativeDelta {
	/// Returns the days through nanoseconds as one exact duration, or `None` on overflow.
	fn time_duration(&self) -> Option<chrono::TimeDelta> {
		let days = chrono::TimeDelta::try_days(self.days())?;
		let hours = chrono::TimeDelta::try_hours(self.hours())?;
		let minutes = chrono::TimeDelta::try_minutes(self.minutes())?;
		let seconds = chrono::TimeDelta::try_seconds(self.seconds())?;
		let nanoseconds = chrono::TimeDelta::nanoseconds(self.nanoseconds());
		let duration = days.checked_add(&hours)?;
		let duration = duration.checked_add(&minutes)?;
		let duration = duration.checked_add(&seconds)?;
		duration.checked_add(&nanoseconds)
	}

	/// Calculates the adjusted year, month, and day from a `RelativeDelta` and source date
	fn date_components<D: Datelike>(&self, source: &D) -> Option<DateComponents> {
		let year = self
			.year()
			.unwrap_or(source.year().into())
			.checked_add(self.years())?;
		let month = self
			.month()
			.map_or(source.month().into(), MonthsType::from)
			.checked_add(self.months())?;
		let (extra_years, month_offset) = (month - 1).div_mod_floor(&12);
		let year = year.checked_add(extra_years)?;
		let month = MonthType::try_from(month_offset + 1).ok()?;

		let day = u32::from(days_in_month(year, month)).min(self.day().map_or(source.day(), u32::from));
		let year = i32::try_from(year).ok()?;

		Some(DateComponents {
			year,
			month: month.into(),
			day,
		})
	}

	fn time_components<D: Timelike>(&self, source: &D) -> TimeComponents {
		TimeComponents {
			hour: self.hour().map_or(source.hour(), u32::from),
			minute: self.minute().map_or(source.minute(), u32::from),
			second: self.second().map_or(source.second(), u32::from),
			nanosecond: self.nanosecond().unwrap_or(source.nanosecond()),
		}
	}

	/// Applies weekday adjustments to a result date
	fn apply_weekday_adjustment<D>(&self, result: D) -> Option<D>
	where
		D: Datelike + CheckedAddDuration,
	{
		if let Some(weekday) = self.weekday() {
			let current = Weekday::from(result.weekday());
			let jump = chrono::TimeDelta::try_days(weekday.days_from(current))?;
			result.checked_add_duration(jump)
		}
		else {
			Some(result)
		}
	}
}

impl<Tz: chrono::TimeZone> ops::Add<&chrono::DateTime<Tz>> for &RelativeDelta {
	type Output = chrono::DateTime<Tz>;

	/// # Panics
	///
	/// Panics if the resulting `DateTime` is invalid due to uncaught cases of invalid additions.
	fn add(self, rhs: &chrono::DateTime<Tz>) -> Self::Output {
		self
			.shift_datetime(rhs)
			.expect("could not add RelativeDelta to datetime")
	}
}

impl RelativeDelta {
	/// Returns `rhs` moved by this delta, or `None` if the result is outside chrono's range, a time
	/// zone transition makes the local time ambiguous or nonexistent, or the duration overflows.
	#[must_use]
	fn shift_datetime<Tz: chrono::TimeZone>(
		&self,
		rhs: &chrono::DateTime<Tz>,
	) -> Option<chrono::DateTime<Tz>> {
		let DateComponents {
			year,
			month,
			day,
		} = self.date_components(rhs)?;
		let TimeComponents {
			hour,
			minute,
			second,
			nanosecond,
		} = self.time_components(rhs);

		let datetime = rhs
			.timezone()
			.with_ymd_and_hms(year, month, day, hour, minute, second)
			.single()
			.and_then(|d| d.with_nanosecond(nanosecond))?;

		let duration = self.time_duration()?;
		let ret = datetime.checked_add_signed(duration)?;
		self.apply_weekday_adjustment(ret)
	}
}

impl<Tz: chrono::TimeZone> ops::Add<chrono::DateTime<Tz>> for &RelativeDelta {
	type Output = chrono::DateTime<Tz>;

	fn add(self, rhs: chrono::DateTime<Tz>) -> Self::Output {
		self + &rhs
	}
}

impl<Tz: chrono::TimeZone> ops::Add<chrono::DateTime<Tz>> for RelativeDelta {
	type Output = chrono::DateTime<Tz>;

	#[allow(clippy::op_ref)]
	fn add(self, rhs: chrono::DateTime<Tz>) -> Self::Output {
		&self + &rhs
	}
}

impl<Tz: chrono::TimeZone> ops::Add<&chrono::DateTime<Tz>> for RelativeDelta {
	type Output = chrono::DateTime<Tz>;

	#[allow(clippy::op_ref)]
	fn add(self, rhs: &chrono::DateTime<Tz>) -> Self::Output {
		&self + rhs
	}
}

impl<Tz: chrono::TimeZone> ops::Add<&RelativeDelta> for &chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	fn add(self, rhs: &RelativeDelta) -> Self::Output {
		rhs + self
	}
}

impl<Tz: chrono::TimeZone> ops::Add<RelativeDelta> for &chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	#[allow(clippy::op_ref)]
	fn add(self, rhs: RelativeDelta) -> Self::Output {
		&rhs + self
	}
}

impl<Tz: chrono::TimeZone> ops::Add<&RelativeDelta> for chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	fn add(self, rhs: &RelativeDelta) -> Self::Output {
		rhs + &self
	}
}

impl<Tz: chrono::TimeZone> ops::Add<RelativeDelta> for chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	#[allow(clippy::op_ref)]
	fn add(self, rhs: RelativeDelta) -> Self::Output {
		&rhs + &self
	}
}

/// Subtracts the delta by adding its negation; unlike addition, only `date - delta` exists.
impl<Tz: chrono::TimeZone> ops::Sub<&RelativeDelta> for &chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	fn sub(self, rhs: &RelativeDelta) -> Self::Output {
		self + (-rhs)
	}
}

impl<Tz: chrono::TimeZone> ops::Sub<RelativeDelta> for &chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	#[allow(clippy::op_ref)]
	fn sub(self, rhs: RelativeDelta) -> Self::Output {
		self - &rhs
	}
}

impl<Tz: chrono::TimeZone> ops::Sub<&RelativeDelta> for chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	fn sub(self, rhs: &RelativeDelta) -> Self::Output {
		&self - rhs
	}
}

impl<Tz: chrono::TimeZone> ops::Sub<RelativeDelta> for chrono::DateTime<Tz> {
	type Output = chrono::DateTime<Tz>;

	#[allow(clippy::op_ref)]
	fn sub(self, rhs: RelativeDelta) -> Self::Output {
		&self - &rhs
	}
}

impl ops::Add<&chrono::NaiveDateTime> for &RelativeDelta {
	type Output = chrono::NaiveDateTime;

	fn add(self, rhs: &chrono::NaiveDateTime) -> Self::Output {
		self
			.shift_naive_datetime(rhs)
			.expect("could not add RelativeDelta to datetime")
	}
}

impl RelativeDelta {
	/// Returns `rhs` moved by this delta, or `None` if the result is not representable.
	#[must_use]
	fn shift_naive_datetime(&self, rhs: &chrono::NaiveDateTime) -> Option<chrono::NaiveDateTime> {
		let DateComponents {
			year,
			month,
			day,
		} = self.date_components(rhs)?;
		let TimeComponents {
			hour,
			minute,
			second,
			nanosecond,
		} = self.time_components(rhs);

		let date = chrono::NaiveDate::from_ymd_opt(year, month, day)?;
		let datetime = date.and_hms_nano_opt(hour, minute, second, nanosecond)?;

		let duration = self.time_duration()?;
		let ret = datetime.checked_add_signed(duration)?;

		self.apply_weekday_adjustment(ret)
	}
}

impl_add_sub!(chrono::NaiveDateTime, chrono::NaiveDateTime);

impl ops::Add<&chrono::NaiveDate> for &RelativeDelta {
	type Output = chrono::NaiveDate;

	fn add(self, rhs: &chrono::NaiveDate) -> Self::Output {
		self
			.shift_date(*rhs)
			.expect("could not add RelativeDelta to date")
	}
}

impl RelativeDelta {
	/// Returns `rhs` moved by this delta, or `None` if the result is not representable.
	#[must_use]
	fn shift_date(&self, rhs: chrono::NaiveDate) -> Option<chrono::NaiveDate> {
		let DateComponents {
			year,
			month,
			day,
		} = self.date_components(&rhs)?;

		let date = chrono::NaiveDate::from_ymd_opt(year, month, day)?;

		let days = chrono::TimeDelta::try_days(self.days())?;
		let ret = date.checked_add_signed(days)?;
		self.apply_weekday_adjustment(ret)
	}
}

impl_add_sub!(chrono::NaiveDate, chrono::NaiveDate);

/// Converts chrono's weekday to the same day.
impl From<chrono::Weekday> for Weekday {
	fn from(weekday: chrono::Weekday) -> Self {
		match weekday {
			chrono::Weekday::Mon => Self::Mon,
			chrono::Weekday::Tue => Self::Tue,
			chrono::Weekday::Wed => Self::Wed,
			chrono::Weekday::Thu => Self::Thu,
			chrono::Weekday::Fri => Self::Fri,
			chrono::Weekday::Sat => Self::Sat,
			chrono::Weekday::Sun => Self::Sun,
		}
	}
}

impl Shift for chrono::NaiveDate {
	fn checked_shift(&self, delta: &RelativeDelta) -> Option<Self> {
		delta.shift_date(*self)
	}
}

impl Shift for chrono::NaiveDateTime {
	fn checked_shift(&self, delta: &RelativeDelta) -> Option<Self> {
		delta.shift_naive_datetime(self)
	}
}

impl<Tz: chrono::TimeZone> Shift for chrono::DateTime<Tz> {
	fn checked_shift(&self, delta: &RelativeDelta) -> Option<Self> {
		delta.shift_datetime(self)
	}
}

#[cfg(test)]
mod tests {
	use similar_asserts::assert_eq;

	use crate::RelativeDelta;

	#[test]
	fn test_ergonomic_constructors_and_checked_add() {
		let date = chrono::NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
		let next_month = date + RelativeDelta::with_months(1).build();
		assert_eq!(
			next_month,
			chrono::NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()
		);

		let maximum = chrono::NaiveDate::MAX;
		assert!(
			RelativeDelta::with_days(1)
				.build()
				.checked_add(&maximum)
				.is_none()
		);
	}

	#[test]
	fn test_weekday_from_chrono() {
		let mut day = chrono::Weekday::Mon;
		for _ in 0..7 {
			let converted = crate::Weekday::from(day);
			let expected = u8::try_from(day.num_days_from_monday()).unwrap();
			assert_eq!(converted.num_days_from_monday(), expected);
			day = day.succ();
		}
	}
}

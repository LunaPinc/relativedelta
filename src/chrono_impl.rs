// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use chrono::{Datelike, Offset, Timelike};
use num_integer::Integer;

use crate::calendar::days_in_month;
use crate::relativedelta::{MonthType, MonthsType};
use crate::shift::sealed::Shift;
use crate::{RelativeDelta, Weekday};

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

impl RelativeDelta {
	/// Returns `rhs` moved by this delta, or `None` if the result is outside chrono's range, the
	/// absolute fields, years and months move it to a local time that a time zone transition repeats
	/// or skips, or the duration overflows.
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

		let date = chrono::NaiveDate::from_ymd_opt(year, month, day)?;
		let whole_second = date.and_hms_opt(hour, minute, second)?;
		let local = whole_second.with_nanosecond(nanosecond)?;

		// `naive_local` would panic within a UTC offset of the ends of chrono's range.
		let source = rhs.naive_utc().checked_add_offset(rhs.offset().fix());
		// Equal unless the absolute fields, years or months changed the local time. Then keep the
		// instant: a repeated local time doesn't say which of its two instants it is, but `rhs` does.
		let datetime = if source == Some(local) {
			rhs.clone()
		}
		else {
			rhs.timezone().from_local_datetime(&local).single()?
		};

		let duration = self.time_duration()?;
		let ret = datetime.checked_add_signed(duration)?;
		self.apply_weekday_adjustment(ret)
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

impl_op_ex_commutative!(+|lhs: &RelativeDelta, rhs: &chrono::NaiveDate| -> chrono::NaiveDate { lhs.checked_add(rhs).expect("could not add RelativeDelta to date") });
impl_op_ex_commutative!(+|lhs: &RelativeDelta, rhs: &chrono::NaiveDateTime| -> chrono::NaiveDateTime { lhs.checked_add(rhs).expect("could not add RelativeDelta to datetime") });
impl_op_ex_commutative!(+ <Tz: chrono::TimeZone> |lhs: &RelativeDelta, rhs: &chrono::DateTime<Tz>| -> chrono::DateTime<Tz> { lhs.checked_add(rhs).expect("could not add RelativeDelta to datetime") });

impl_op_ex!(-|lhs: &chrono::NaiveDate, rhs: &RelativeDelta| -> chrono::NaiveDate { lhs + (-rhs) });
impl_op_ex!(
	-|lhs: &chrono::NaiveDateTime, rhs: &RelativeDelta| -> chrono::NaiveDateTime { lhs + (-rhs) }
);
impl_op_ex!(- <Tz: chrono::TimeZone> |lhs: &chrono::DateTime<Tz>, rhs: &RelativeDelta| -> chrono::DateTime<Tz> { lhs + (-rhs) });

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
	use chrono::{
		DateTime, FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, TimeDelta, TimeZone, Utc,
	};
	use similar_asserts::assert_eq;

	use crate::{RelativeDelta, Weekday};

	/// New York around the end of DST in 2024: UTC-4 until 2024-11-03 06:00 UTC and UTC-5 from then
	/// on, so that the local times 01:00..02:00 of that day occur twice.
	#[derive(Clone, Debug)]
	struct NewYork;

	impl NewYork {
		const DAYLIGHT: FixedOffset = FixedOffset::west_opt(4 * 3600).unwrap();
		const STANDARD: FixedOffset = FixedOffset::west_opt(5 * 3600).unwrap();
	}

	impl TimeZone for NewYork {
		type Offset = FixedOffset;

		fn from_offset(_: &FixedOffset) -> Self {
			Self
		}

		fn offset_from_local_date(&self, local: &NaiveDate) -> MappedLocalTime<FixedOffset> {
			self.offset_from_local_datetime(&local.and_hms_opt(0, 0, 0).unwrap())
		}

		fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
			let candidates = [Self::DAYLIGHT, Self::STANDARD].map(|offset| {
				(self.offset_from_utc_datetime(&(*local - offset)) == offset).then_some(offset)
			});
			match candidates {
				[Some(earlier), Some(later)] => MappedLocalTime::Ambiguous(earlier, later),
				[Some(offset), None] | [None, Some(offset)] => MappedLocalTime::Single(offset),
				[None, None] => MappedLocalTime::None,
			}
		}

		fn offset_from_utc_date(&self, utc: &NaiveDate) -> FixedOffset {
			self.offset_from_utc_datetime(&utc.and_hms_opt(0, 0, 0).unwrap())
		}

		fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> FixedOffset {
			let end_of_dst = Utc.with_ymd_and_hms(2024, 11, 3, 6, 0, 0).unwrap();
			if *utc < end_of_dst.naive_utc() {
				Self::DAYLIGHT
			}
			else {
				Self::STANDARD
			}
		}
	}

	#[test]
	fn test_repeated_hour_keeps_the_instant() {
		let first: DateTime<Utc> = "2024-11-03T01:30:00-04:00".parse().unwrap();
		let second: DateTime<Utc> = "2024-11-03T01:30:00-05:00".parse().unwrap();
		let cases = [
			(RelativeDelta::default(), 0),
			(RelativeDelta::with_hour(1).and_minute(30).build(), 0),
			(RelativeDelta::with_hours(1).build(), 1),
			(RelativeDelta::with_hours(-1).build(), -1),
			(RelativeDelta::with_days(1).build(), 24),
			(RelativeDelta::with_weekday(Weekday::Mon).build(), 24),
		];
		for start in [first, second] {
			let zoned = start.with_timezone(&NewYork);
			for (delta, hours) in cases {
				let expected = start + TimeDelta::hours(hours);
				let shifted = delta.checked_add(&zoned).map(|shifted| shifted.to_utc());
				assert_eq!(shifted, Some(expected), "{delta:?} from {zoned}");
			}
		}

		let on_the_hour = RelativeDelta::with_minute(0).build();
		assert_eq!(
			on_the_hour.checked_add(&second.with_timezone(&NewYork)),
			None
		);
	}

	#[test]
	fn test_local_time_past_the_end_of_the_range_does_not_panic() {
		let one_hour_east = FixedOffset::east_opt(3600).unwrap();
		let maximum = DateTime::<Utc>::MAX_UTC.with_timezone(&one_hour_east);
		assert_eq!(RelativeDelta::default().checked_add(&maximum), None);
	}

	#[test]
	fn test_rule_landing_in_the_repeated_hour_is_none() {
		let month_before = NewYork.with_ymd_and_hms(2024, 10, 3, 1, 30, 0).unwrap();
		let one_month = RelativeDelta::with_months(1).build();
		assert_eq!(one_month.checked_add(&month_before), None);
	}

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

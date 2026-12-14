// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Rules applied to a `chrono::DateTime` around the transitions of its time zone.

#![cfg(feature = "chrono-04")]

use chrono::{
	DateTime, FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, TimeDelta, TimeZone, Utc,
};
use relativedelta::{RelativeDelta, Weekday};
use similar_asserts::assert_eq;

/// New York with the DST of 2024 only: UTC-4 from 2024-03-10 07:00 UTC to 2024-11-03 06:00 UTC, and
/// UTC-5 otherwise. The local times 02:00..03:00 are skipped on the first of those days, and
/// 01:00..02:00 occur twice on the second.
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
		let start_of_dst = Utc.with_ymd_and_hms(2024, 3, 10, 7, 0, 0).unwrap();
		let end_of_dst = Utc.with_ymd_and_hms(2024, 11, 3, 6, 0, 0).unwrap();
		if (start_of_dst..end_of_dst).contains(&utc.and_utc()) {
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
fn test_rule_landing_in_a_skipped_or_repeated_hour_is_none() {
	let one_month = RelativeDelta::with_months(1).build();
	let before_skipped = NewYork.with_ymd_and_hms(2024, 2, 10, 2, 30, 0).unwrap();
	assert_eq!(one_month.checked_add(&before_skipped), None);

	let before_repeated = NewYork.with_ymd_and_hms(2024, 10, 3, 1, 30, 0).unwrap();
	assert_eq!(one_month.checked_add(&before_repeated), None);
}

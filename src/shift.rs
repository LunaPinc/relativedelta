// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::RelativeDelta;

/// Holds the method behind [`Shift`], out of reach of other crates so that only this crate can
/// implement [`Shift`] and the method is reachable only through [`RelativeDelta::checked_add`].
pub(crate) mod sealed {
	use crate::RelativeDelta;

	pub trait Shift: Sized {
		/// Returns `self` moved by `delta`, or `None` if the result is not representable.
		fn checked_shift(&self, delta: &RelativeDelta) -> Option<Self>;
	}
}

/// A type that a [`RelativeDelta`] can be added to with [`RelativeDelta::checked_add`]: a date or
/// date-time type, or another [`RelativeDelta`].
///
/// The trait is sealed: this crate implements it for each supported type, depending on the
/// enabled features.
///
/// - **`chrono-04`**: `chrono::NaiveDate`, `chrono::NaiveDateTime` and `chrono::DateTime<Tz>`.
/// - **`time-03`**: `time::Date`, `time::PrimitiveDateTime`, `time::OffsetDateTime` and
///   `time::UtcDateTime`.
/// - **`jiff-1`**: `jiff::civil::Date`, `jiff::civil::DateTime`, `jiff::Timestamp` and
///   `jiff::ZonedDateTime`.
/// - **always**: [`RelativeDelta`], where adding is the `+` between two rules.
///
/// Code that calls [`RelativeDelta::checked_add`] or the `+`/`-` operators compiles unchanged
/// when switching between these backends.
pub trait Shift: sealed::Shift {}

impl<T: sealed::Shift> Shift for T {}

impl RelativeDelta {
	/// Adds this delta to `rhs` without panicking.
	///
	/// This is the fallible form of `rhs + delta`. Absolute fields replace the matching fields of
	/// `rhs` first, then years and months are added with the day clamped to the length of the
	/// resulting month, then days through nanoseconds are added as an exact duration, and finally
	/// the weekday, if any, moves the result to its `nth` occurrence.
	///
	/// A date type without a time of day (`chrono::NaiveDate`, `time::Date`, `jiff::civil::Date`)
	/// uses only the date fields and the days of the delta: its hours and smaller units are
	/// ignored, so adding 23 hours to a date leaves it unchanged.
	///
	/// Returns `None` if the result is outside the range of `T` or a duration overflows. With a time
	/// zone, it also returns `None` if the absolute fields, years and months move `rhs` to a local
	/// time that a transition skips or repeats, such as 01:30 on the day the clocks go back. A delta
	/// that leaves the local time as it is at that point, such as one hour, keeps the instant of
	/// `rhs`, so it applies within a repeated hour too.
	///
	/// With another [`RelativeDelta`] as `rhs`, it returns `self + rhs`, or `None` when a relative
	/// field overflows `i64`:
	///
	/// ```
	/// use relativedelta::RelativeDelta;
	///
	/// let one_day = RelativeDelta::with_days(1).build();
	/// assert_eq!(one_day.checked_add(&one_day), Some(RelativeDelta::with_days(2).build()));
	/// assert_eq!(RelativeDelta::with_days(i64::MAX).build().checked_add(&one_day), None);
	/// ```
	#[cfg_attr(
		feature = "jiff-1",
		doc = r"

# Examples

The last day of March, from any date in the year:

```
use jiff::civil::date;
use relativedelta::RelativeDelta;

let last_of_march = RelativeDelta::with_month(3)
	.and_day(1)
	.and_months(1)
	.and_days(-1)
	.build();
assert_eq!(last_of_march.checked_add(&date(2020, 4, 28)), Some(date(2020, 3, 31)));

let one_day = RelativeDelta::with_days(1).build();
assert_eq!(one_day.checked_add(&jiff::civil::Date::MAX), None);
```
"
	)]
	#[must_use]
	pub fn checked_add<T: Shift>(&self, rhs: &T) -> Option<T> {
		rhs.checked_shift(self)
	}
}

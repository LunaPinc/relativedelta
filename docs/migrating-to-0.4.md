# Migrating from 0.3 to 0.4

0.4 removes the abbreviated constructors and the backend-specific methods, gives weekdays and
build errors their own types, makes absolute setters take plain values, and makes arithmetic
between rules follow dateutil. The serialized shape of `RelativeDelta` is unchanged apart from
`months_f`, which is gone, so stored rules keep loading. The MSRV stays at 1.88.

## Update `Cargo.toml`

The backend features now name the backend's major version:

| 0.3 | 0.4 |
|-----|-----|
| `chrono` | `chrono-04` |
| `time` | `time-03` |
| (new) | `jiff-1` |

```toml
[dependencies]
relativedelta = { version = "0.4", features = ["chrono-04"] }
```

The `jiff-1` backend is new in 0.4, and the `time-03` backend now also covers `time::Date`. The
`schemars` feature now turns on `serde`.

## Changes that stop code from compiling

### Absolute setters take a value or an `Option`

`with_year`, `with_month`, `with_day`, `with_hour`, `with_minute`, `with_second`,
`with_nanosecond` and their `and_*` builder counterparts take `impl Into<Option<T>>`. Existing calls
with `Some(..)` and `None` still compile; the `Some` can go. These setters are no longer `const fn`.

### Weekdays are an `NthWeekday`

The `(Weekday, i64)` pair is now `NthWeekday`, built with `Weekday::nth` or converted from a plain
`Weekday`, which means the first occurrence. `with_weekday` takes one argument like `and_weekday`,
and the `weekday()` getter returns `Option<NthWeekday>`.

```diff
-RelativeDelta::with_day(Some(1)).and_weekday(Some((Weekday::Fri, 2))).build()
+RelativeDelta::with_day(1).and_weekday(Weekday::Fri.nth(2)).build()

-RelativeDelta::with_weekday(Weekday::Mon, 1).build()
+RelativeDelta::with_weekday(Weekday::Mon).build()

-let (weekday, nth) = delta.weekday().unwrap();
+let target = delta.weekday().unwrap();
+let (weekday, nth) = (target.weekday(), target.n().get());
```

### The abbreviated constructors are gone

Chain the named setters instead; each one says which field it sets.

```diff
-RelativeDelta::yysmmsdds(Some(2020), 1, Some(1), 3, None, 12).build()
+RelativeDelta::with_year(2020).and_years(1).and_month(1).and_months(3).and_days(12).build()

-RelativeDelta::hhsmmssss(Some(12), 1, Some(30), 15, Some(45), 20).build()
+RelativeDelta::with_hour(12).and_hours(1).and_minute(30).and_minutes(15).and_second(45).and_seconds(20).build()
```

`Builder::and_yysmmsdds` and `Builder::and_hhsmmssss` go the same way. For the fractional
`ysmsdshsmsssns_f`, set the whole units: a year and a half is `with_years(1).and_months(6)`, and a
day and a half `with_days(1).and_hours(12)`. Multiplying a whole-number rule carries fractions of
years and days down the same way, but drops a fraction of a month.

`Builder::new`, deprecated since 0.3, is removed; call `build()`.

### `months_f` is gone

0.3 stored the fraction of a month left over by multiplication in `months_f`, but never applied it
to a date. The field, `months_f()` and `and_months_f` are removed. Multiplication drops the
fraction instead, so the result is the same when the rule is applied. Stored rules that contain
`months_f` still load; the field is ignored.

### The backend-specific `checked_add_*` methods are gone

Call `checked_add`, which takes every supported type.

| 0.3 | 0.4 |
|-----|-----|
| `checked_add_date` | `checked_add` |
| `checked_add_naive_datetime` | `checked_add` |
| `checked_add_datetime` | `checked_add` |
| `checked_add_primitive_datetime` | `checked_add` |
| `checked_add_offset_datetime` | `checked_add` |
| `checked_add_utc_datetime` | `checked_add` |

### Rules no longer convert to dates

`TryFrom<RelativeDelta>` for `chrono::NaiveDateTime` and `time::PrimitiveDateTime` is removed. A
rule moves a date; apply it to one instead:

```diff
-let start: chrono::NaiveDateTime = RelativeDelta::with_year(2020).and_month(4).and_day(28).build().try_into()?;
+let start = chrono::NaiveDateTime::MIN + RelativeDelta::with_year(2020).and_month(4).and_day(28).and_hour(0).build();
```

Or build the date with the backend directly.

### `num_days_in_month` is private

Use the backend's own: `NaiveDate::num_days_in_month`, `time::Month::length` or
`jiff::civil::Date::days_in_month`.

### `Weekday` from a number is fallible

`From<u8>` wrapped silently, so `Weekday::from(8)` was Tuesday. `TryFrom<u8>` accepts `0..=6` from
Monday and returns `InvalidWeekday` otherwise. `num_traits::FromPrimitive` is no longer
implemented. If the number came from a backend, convert the backend's weekday directly; `Weekday`
implements `From` for `chrono::Weekday`, `time::Weekday` and `jiff::civil::Weekday`.

```diff
-let weekday = Weekday::from(date.weekday().num_days_from_monday() as u8);
+let weekday = Weekday::from(date.weekday());
```

### Division takes a float

`Div<usize>` and `Div<f32>` are removed; divide by an `f64`.

```diff
-delta / 2usize
+delta / 2.0
```

## Changes in behaviour

These compile unchanged but can give different results. Check code that relies on them.

- **Invalid fields are errors, not panics, when reading stored rules.** Deserializing a rule with
  `month: 13` returned a panic; it now returns the deserializer's error. `Builder::try_build`
  returns the same `BuildError` in code, and `build` still panics.
- **Combining rules keeps absolute fields.** `a + b` used to drop every absolute field and the
  weekday; it now takes each from `b` where set and from `a` otherwise. `a - b` takes them from `a`
  first. Multiplication now keeps the weekday too.
- **Weekdays follow dateutil.** The `nth` occurrence counts the date itself, in both directions:
  `Weekday::Mon.nth(-1)` on a Monday is that Monday. An `nth` of 0 behaves as 1.
- **`time::OffsetDateTime` keeps its offset.** Adding a rule to a date-time at `+02:00` returned
  the result at `+00:00` with the same wall-clock time.
- **Adding to a date no longer panics on overflow.** The `checked_add_*` methods on chrono and time
  types panicked when years, months or durations overflowed; `checked_add` returns `None`, as it
  already did for out-of-range dates.
- **Arithmetic between rules panics on overflow in every build.** `+`, `-`, negation, `*`, `/`
  and `total_months` used to wrap silently in release builds when an `i64` field overflowed; they
  now panic with a message naming the field. Dividing by zero panics too. `checked_add`,
  `checked_sub`, `checked_neg`, `checked_mul`, `checked_div` and `checked_total_months` return
  `None` instead.

## Licence

The licence is `MPL-2.0`; 0.3 declared `MPL-2.0+`.

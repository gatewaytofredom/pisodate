"""This module defines a Duration class compatible with isodate.duration.Duration."""

from __future__ import annotations

from datetime import date, datetime, timedelta
from decimal import ROUND_FLOOR, Decimal
from typing import Any, overload


def fquotmod(val: Decimal, low: int, high: int) -> tuple[int, Decimal]:
    """A divmod function with boundaries using Decimal floor division."""
    a, b = val - low, high - low
    div = (a / b).to_integral(ROUND_FLOOR)
    mod = a - div * b
    mod += low
    return int(div), mod


def max_days_in_month(year: int, month: int) -> int:
    """Determine the number of days of a specific month in a specific year."""
    if month in (1, 3, 5, 7, 8, 10, 12):
        return 31
    if month in (4, 6, 9, 11):
        return 30
    if ((year % 400) == 0) or ((year % 100) != 0) and ((year % 4) == 0):
        return 29
    return 28


class Duration:
    """A class which represents an ISO 8601 duration with years and months."""

    def __init__(
        self,
        days: float = 0,
        seconds: float = 0,
        microseconds: float = 0,
        milliseconds: float = 0,
        minutes: float = 0,
        hours: float = 0,
        weeks: float = 0,
        months: float | Decimal = 0,
        years: float | Decimal = 0,
    ) -> None:
        if not isinstance(months, Decimal):
            months = Decimal(str(months))
        if not isinstance(years, Decimal):
            years = Decimal(str(years))
        self.months = months
        self.years = years
        self.tdelta = timedelta(days, seconds, microseconds, milliseconds, minutes, hours, weeks)

    def __getstate__(self) -> dict[str, Any]:
        return self.__dict__

    def __setstate__(self, state: dict[str, Any]) -> None:
        self.__dict__.update(state)

    def __getattr__(self, name: str) -> Any:
        """Provide direct access to attributes of included timedelta instance."""
        return getattr(self.tdelta, name)

    def __str__(self) -> str:
        """Return a string representation of this duration similar to timedelta."""
        params: list[str] = []
        if self.years:
            params.append(f"{int(self.years)} years")
        if self.months:
            suffix = "month" if self.months <= 1 else "months"
            params.append(f"{int(self.months)} {suffix}")
        params.append(str(self.tdelta))
        return ", ".join(params)

    def __repr__(self) -> str:
        """Return a string suitable for repr(x) calls."""
        return (
            f"{self.__class__.__module__}.{self.__class__.__name__}"
            f"({self.tdelta.days}, {self.tdelta.seconds}, {self.tdelta.microseconds}, "
            f"years={int(self.years)}, months={int(self.months)})"
        )

    def __hash__(self) -> int:
        """Return a hash of this instance."""
        return hash((self.tdelta, self.months, self.years))

    def __neg__(self) -> Duration:
        """Return a new Duration instance with all components negated."""
        negduration = Duration(years=-self.years, months=-self.months)
        negduration.tdelta = -self.tdelta
        return negduration

    @overload
    def __add__(self, other: Duration | timedelta) -> Duration: ...

    @overload
    def __add__(self, other: datetime) -> datetime: ...

    @overload
    def __add__(self, other: date) -> date: ...

    def __add__(self, other: Duration | timedelta | date | datetime) -> Duration | date | datetime:
        """+ operator for Durations."""
        if isinstance(other, Duration):
            newduration = Duration(
                years=self.years + other.years,
                months=self.months + other.months,
            )
            newduration.tdelta = self.tdelta + other.tdelta
            return newduration
        if isinstance(other, (date, datetime)):
            if not (float(self.years).is_integer() and float(self.months).is_integer()):
                raise ValueError("fractional years or months not supported for date calculations")
            newmonth = other.month + self.months
            carry, newmonth = fquotmod(newmonth, 1, 13)
            newyear = other.year + self.years + carry
            maxdays = max_days_in_month(int(newyear), int(newmonth))
            newday = maxdays if other.day > maxdays else other.day
            newdt = other.replace(year=int(newyear), month=int(newmonth), day=int(newday))
            return self.tdelta + newdt
        if isinstance(other, timedelta):
            newduration = Duration(years=self.years, months=self.months)
            newduration.tdelta = self.tdelta + other
            return newduration
        return NotImplemented

    __radd__ = __add__

    def __mul__(self, other: int) -> Duration:
        if isinstance(other, int):
            newduration = Duration(years=self.years * other, months=self.months * other)
            newduration.tdelta = self.tdelta * other
            return newduration
        return NotImplemented

    __rmul__ = __mul__

    def __sub__(self, other: Duration | timedelta) -> Duration:
        """- operator for Durations."""
        if isinstance(other, Duration):
            newduration = Duration(
                years=self.years - other.years,
                months=self.months - other.months,
            )
            newduration.tdelta = self.tdelta - other.tdelta
            return newduration
        try:
            newduration = Duration(years=self.years, months=self.months)
            newduration.tdelta = self.tdelta - other
            return newduration
        except TypeError:
            pass
        return NotImplemented

    @overload
    def __rsub__(self, other: Duration | timedelta) -> Duration: ...

    @overload
    def __rsub__(self, other: datetime) -> datetime: ...

    @overload
    def __rsub__(self, other: date) -> date: ...

    def __rsub__(self, other: Duration | date | datetime | timedelta) -> Duration | date | datetime:
        """Reverse - operator for Durations."""
        if isinstance(other, timedelta):
            tmpdur = Duration()
            tmpdur.tdelta = other
            return tmpdur - self
        if isinstance(other, (date, datetime)):
            if not (float(self.years).is_integer() and float(self.months).is_integer()):
                raise ValueError("fractional years or months not supported for date calculations")
            newmonth = other.month - self.months
            carry, newmonth = fquotmod(newmonth, 1, 13)
            newyear = other.year - self.years + carry
            maxdays = max_days_in_month(int(newyear), int(newmonth))
            newday = maxdays if other.day > maxdays else other.day
            newdt = other.replace(year=int(newyear), month=int(newmonth), day=int(newday))
            return newdt - self.tdelta
        return NotImplemented

    def __eq__(self, other: object) -> bool:
        """== operator."""
        if isinstance(other, Duration):
            return (self.years * 12 + self.months) == (
                other.years * 12 + other.months
            ) and self.tdelta == other.tdelta
        if self.years == 0 and self.months == 0:
            return self.tdelta == other
        return False

    def __ne__(self, other: object) -> bool:
        """!= operator."""
        if isinstance(other, Duration):
            return (self.years * 12 + self.months) != (
                other.years * 12 + other.months
            ) or self.tdelta != other.tdelta
        if self.years == 0 and self.months == 0:
            return self.tdelta != other
        return True

    def totimedelta(
        self, start: date | datetime | None = None, end: date | datetime | None = None
    ) -> timedelta:
        """Convert this duration into a timedelta object using a start or end anchor."""
        if start is None and end is None:
            raise ValueError("start or end required")
        if start is not None and end is not None:
            raise ValueError("only start or end allowed")
        if start is not None:
            if isinstance(start, datetime):
                return (start + self) - start
            return (start + self) - start
        if isinstance(end, datetime):
            return end - (end - self)
        assert end is not None
        return end - (end - self)

//! Gregorian day arithmetic adapted from PixelPerch (MIT, Rover1218).

use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Day {
    pub fn today() -> Day {
        let t = unsafe { GetLocalTime() };
        Day {
            year: t.wYear.into(),
            month: t.wMonth as u8,
            day: t.wDay as u8,
        }
    }

    /// Days since 1 January 1970.
    pub fn number(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = (i64::from(self.month) + 9) % 12;
        let doy = (153 * m + 2) / 5 + i64::from(self.day) - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_leap_day_numbers() {
        assert_eq!(
            Day {
                year: 1970,
                month: 1,
                day: 1
            }
            .number(),
            0
        );
        let a = Day {
            year: 2024,
            month: 2,
            day: 29,
        }
        .number();
        let b = Day {
            year: 2024,
            month: 3,
            day: 1,
        }
        .number();
        assert_eq!(b - a, 1);
    }
}

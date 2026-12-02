use std::path::Path;
use std::{env, fs};

use super::day::Day;

fn read_file_base(filepath: impl AsRef<Path>) -> String {
    let f = fs::read_to_string(&filepath);
    f.unwrap_or_else(|error| {
        panic!(
            "Error reading file \"{}\": {:?}",
            filepath.as_ref().to_str().unwrap(),
            error
        )
    })
}

fn read_data_file(folder: &str, file_name: &str) -> String {
    let cwd = env::current_dir().unwrap();
    let filepath = cwd.join("data").join(folder).join(file_name);

    read_file_base(filepath)
}

/// Reads `data/inputs/<day>.txt` to a string.
/// # Panics
///
/// if the file does not exist or cannot be read.
#[must_use]
pub fn read_file_inputs(day: &Day) -> String {
    read_data_file("inputs", &format!("{}.txt", day))
}

/// Reads `data/examples/<day>.txt` to a string.
/// # Panics
///
/// if the file does not exist or cannot be read.
#[must_use]
pub fn read_file_examples(day: &Day) -> String {
    read_data_file("examples", &format!("{}.txt", day))
}

/// Reads `data/examples/<day>-<part>.txt` to a string, e.g. `01-2.txt`.
/// # Panics
///
/// if the file does not exist or cannot be read.
#[must_use]
pub fn read_file_examples_part(day: &Day, part: u8) -> String {
    read_data_file("examples", &format!("{}-{}.txt", day, part))
}

#[macro_export]
macro_rules! solution {
    () => {
        $crate::solution!(PartSolution::None, PartSolution::None);
    };
    ($solution_1:expr) => {
        $crate::solution!($solution_1, PartSolution::None);
    };
    ($solution_1:expr, $solution_2:expr) => {
        /// The current day.
        static DAY: std::sync::LazyLock<$crate::shared::day::Day> =
            std::sync::LazyLock::new(|| {
                use std::path::Path;

                let path = Path::new(file!());
                let file_stem = path
                    .file_stem()
                    .expect("No stem found")
                    .to_str()
                    .expect("Invalid str");

                std::str::FromStr::from_str(file_stem).expect("Could not convert input to Day")
            });

        fn main() {
            // use advent_of_code_2022::template::runner::*;
            let input = $crate::shared::solution::read_file_inputs(&DAY);

            let part_1_expected_solution: PartSolution = PartSolution::from($solution_1);

            let s = Solution {};

            assert_eq!(part_1_expected_solution, s.part_1(&input));

            let part_2_expected_solution: PartSolution = PartSolution::from($solution_2);

            assert_eq!(part_2_expected_solution, s.part_2(&input));
            // run_part(part_one, &input, &DAY, 1);
            // run_part(part_two, &input, &DAY, 2);
        }

        pub struct Solution {}
    };
}

use advent_of_code_2022::shared::{PartSolution, Parts};

advent_of_code_2022::solution!();

impl Parts for Solution {
    fn part_1(&self, _input: &str) -> PartSolution {
        None.into()
    }

    fn part_2(&self, _input: &str) -> PartSolution {
        None.into()
    }
}

#[cfg(test)]
mod test {
    mod part_1 {
        use advent_of_code_2022::shared::PartSolution;
        use advent_of_code_2022::{test_example_part_1, test_part_1};

        #[test]
        fn outcome() {
            test_part_1!(PartSolution::None);
        }

        #[test]
        fn example() {
            test_example_part_1!(PartSolution::None);
        }
    }

    mod part_2 {
        use advent_of_code_2022::shared::PartSolution;
        use advent_of_code_2022::{test_example_part_2, test_part_2};

        #[test]
        fn outcome() {
            test_part_2!(PartSolution::None);
        }

        #[test]
        fn example() {
            test_example_part_2!(PartSolution::None);
        }
    }
}

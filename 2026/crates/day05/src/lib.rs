//! # Day 05 (Rhythmic Factory)
//!
//! You exit the mountain pass and turn the corner to arrive at some kind of large manufacturing facility. Although the
//! facility produces a vast assortment of useful components, what you're here for today is multiple large tanks of
//! magic smoke.
//!
//! The Elves don't need any help loading the magic smoke onto the train, so you spend a few minutes exploring the
//! interesting machines in the facility. In one room, a group of Elves is struggling to operate what appears to be a
//! normal microwave.
//!
//! As you approach, you discover that the Elves are just trying to figure out how to input the appropriate cook time
//! for their lunch. Once you're close enough to read the button labels, you immediately realize the problem: this isn't
//! actually a normal microwave at all. It's a fancy microwave.
//!
//! Fancy microwaves are similar to normal microwaves. They have a screen which can display digits, and they have
//! buttons that let you input the cook time. However, one important difference is that fancy microwaves have unusual
//! buttons (for optimized product experience ergonomics, apparently).
//!
//! The screen initially displays the value 0. The available buttons (your puzzle input) might be any of the following,
//! where A and B are placeholders for numbers:
//!
//! - `[A]`: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with `A`
//!   instead.) So, if the screen currently shows 0, pushing `[3]` once would change the value to 3, and pushing it a
//!   second time would change the value to 33.
//! - `[*A]`: When pressed, multiplies the displayed value by `A`. If the screen currently shows 0, pushing `[*11]` once
//!   would leave the value as 0; if the screen currently shows 123, pushing `[*11]` would change the value to 1353.
//! - `[/A]`: When pressed, divides the displayed value by `A`, rounded down. If the screen currently shows 118, pushing
//!   `[/7]` would change the value to 16; pushing `[/7]` again would change the value to 2.
//! - `[A->B]`: When pressed, replaces all instances of `A` in the displayed value with `B`. If the screen currently
//!   shows 101, pushing `[1->8]` would change the value to 808. If the screen currently shows 0, pushing `[0->8]` would
//!   change the value to 8.
//! - `[oct]`: When pressed, replaces the displayed value with the digits of its octal representation. If the screen
//!   currently shows 123, pushing `[oct]` would change the value to 173; pushing `[oct]` a second time would change the
//!   value to 255.
//! - `[bksp]`: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one
//!   digit, the value becomes 0 instead.) If the screen currently shows 26, pushing `[bksp]` would change the value to
//!   2; pushing `[bksp]` a second time would change the value to 0, and pushing `[bksp]` again would leave the value as
//!   0.
//!
//! Rather than call you every time they want to cook something in the microwave, the Elves would like to know every
//! number that they can reach with at most three button presses (starting from the screen displaying 0).
//!
//! ## Part One
//! Considering just the buttons on the Elves' fancy microwave, what is the sum of every number reachable in at most
//! three button presses?
//!
//! ## Part Two
//! Sometimes, when their code is compiling, the Elves have time for more than three button presses. They'd like to know
//! every number they can make using the buttons on the fancy microwave.
//!
//! Of course, even fancy microwaves have limits, regardless of what the fancy salespeople want you to believe. In this
//! case, the fancy microwave's screen can only display at most four digits. As a safety feature, if a button would
//! cause the value displayed by the screen to exceed four digits, that button instead does nothing.
//!
//! What is the sum of every number reachable in any number of button presses?
mod parser;

use common::{Input, Solution};
use rustc_hash::FxHashSet;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid input at: \"{0}\"")]
    Parse(String),
}

enum Button {
    Digit(u8),
    Multiply(u16),
    Divide(u16),
    Replace(u16, u16),
    Octal,
    Backspace,
}

fn fat_elven_finger(display: u32, button: &Button) -> u32 {
    match button {
        Button::Digit(n) if display == 0 => *n as u32,
        Button::Digit(n) => (display * 10) + (*n as u32),
        Button::Multiply(n) => (*n as u32) * display,
        Button::Divide(n) => display / (*n as u32),
        Button::Replace(a, b) => {
            let replaced = display.to_string().replace(&a.to_string(), &b.to_string());
            u32::from_str_radix(&replaced, 10).expect("string conversion does not contain non-digit characters")
        },
        Button::Octal => {
            u32::from_str_radix(&format!("{:o}", display), 10).expect("octal numbers always contain digit characters")
        },
        // Integer type will automatically throw away the decimal
        Button::Backspace => display / 10,
    }
}

pub struct Day05 {
    buttons: Vec<Button>,
}
impl Solution for Day05 {
    type Error = Error;

    fn parse(input: impl Input) -> Result<Self, Self::Error> {
        let buttons = parser::parse(input.as_str())?;
        Ok(Self { buttons })
    }

    fn part1(&self) -> String {
        let mut possibilities: FxHashSet<u32> = FxHashSet::default();

        // For a single button press, and the initial button of a sequence, only digit/replace buttons do anything.
        let initial = self.buttons.iter().filter(|button| match button {
            Button::Digit(n) if *n > 0 => true,
            Button::Replace(a, b) if *a == 0 && *b > 0 => true,
            _ => false,
        });

        let display = 0;
        for button1 in initial {
            let display = fat_elven_finger(display, button1);
            possibilities.insert(display);
            for button2 in self.buttons.iter() {
                let display = fat_elven_finger(display, button2);
                possibilities.insert(display);
                for button3 in self.buttons.iter() {
                    let display = fat_elven_finger(display, button3);
                    possibilities.insert(display);
                }
            }
        }
        let sum: u32 = possibilities.iter().sum();
        tracing::info!(possibilities = possibilities.len(), "Possibilities calculated.");
        sum.to_string()
    }

    fn part2(&self) -> String {
        // Stack overflowing shouldn't be a problem because the maximum display value can be 10,000 and the maximum
        // number of stacks should be much, much less than that but I can't be bothered to figure out that number.
        fn recursion(possibilities: &mut FxHashSet<u32>, display: u32, buttons: &[Button]) {
            for button in buttons.iter() {
                let result = fat_elven_finger(display, button);
                if result >= 10_000 || possibilities.contains(&result) {
                    // If result is over 10,000 then pressing this button has no effect. Which is the same as choosing another
                    // button, this branch's recursion is the same as following the branch of the next-pressed button and
                    // doesn't need to be followed.
                    // Because the same set of buttons is available to use every time, if this number has already been recorded
                    // then another recursive branch will already been following it.
                    continue;
                }
                possibilities.insert(result);
                recursion(possibilities, result, buttons);
            }
        }

        let mut possibilities: FxHashSet<u32> = FxHashSet::default();
        recursion(&mut possibilities, 0, &self.buttons.as_slice());
        possibilities.iter().sum::<u32>().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::RawInput;
    use rstest::rstest;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    /// For example, suppose the fancy microwave had these buttons:
    ///
    /// ```text
    /// [9] [*9] [/2] [1->9] [oct] [bksp]
    /// ```
    ///
    /// Starting from 0, you could obtain the following numbers with at most three button presses (where each number is
    /// followed by an example method to obtain it):
    ///
    /// ```text
    /// 0: (no buttons pushed)
    /// 1: [9][oct][bksp]
    /// 2: [9][/2][/2]
    /// 4: [9][/2]
    /// 5: [9][oct][/2]
    /// 8: [9][*9][bksp]
    /// 9: [9]
    /// 11: [9][oct]
    /// 13: [9][oct][oct]
    /// 36: [9][/2][*9]
    /// 40: [9][*9][/2]
    /// 49: [9][9][/2]
    /// 81: [9][*9]
    /// 89: [9][*9][1->9]
    /// 99: [9][9]
    /// 119: [9][oct][9]
    /// 121: [9][*9][oct]
    /// 143: [9][9][oct]
    /// 729: [9][*9][*9]
    /// 819: [9][*9][9]
    /// 891: [9][9][*9]
    /// 999: [9][9][9]
    /// ```
    ///
    /// The sum of all of these numbers (counting each distinct number only once) is 4268.
    #[rstest]
    fn test_part1() {
        let solution = Day05::parse(RawInput::new(INPUT)).unwrap();
        assert_eq!("4268", solution.part1());
    }

    /// So, if the displayed value were 4096, pushing `[*2]` would change the value to 8192. However, pushing `[*2]`
    /// while the screen shows 8192 would have no effect, leaving the displayed value as 8192.
    ///
    /// Consider the above example again. Starting from 0, you could obtain many different numbers with any number of
    /// button presses. The sum of every distinct number you could obtain is 35332647.
    ///
    /// What is the sum of every number reachable in any number of button presses?
    #[rstest]
    fn test_part2() {
        let solution = Day05::parse(RawInput::new(INPUT)).unwrap();
        assert_eq!("35332647", solution.part2());
    }
}

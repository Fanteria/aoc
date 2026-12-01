use crate::tasks::TaskRun;
use ahash::HashMap;
use anyhow::Result;
use itertools::Itertools;
use std::fmt::Display;

pub struct Day01;

impl Day01 {
    fn read_lines(input: &str) -> impl DoubleEndedIterator<Item = (u32, u32)> + use<'_> {
        input.lines().map(|line| line.parse::<u32>().unwrap())
            .fold(HashMap::<u32, u32>::default(), |mut map, val| {
                *map.entry(val).or_insert(1) += 1;
                map
            })
            .into_iter()
            .sorted_by(|(_, a), (_, b)| Ord::cmp(a, b))
    }
}

impl TaskRun for Day01 {
    fn normal(input: &str) -> Result<impl Display> {
        Ok(Self::read_lines(input)
            .rev()
            .take(3)
            .map(|(val, _)| val)
            .product::<u32>())
    }

    fn bonus(input: &str) -> Result<impl Display> {
        Ok(Self::read_lines(input)
            .take(3)
            .map(|(val, _)| val)
            .product::<u32>())
    }
}
